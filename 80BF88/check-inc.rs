mod biu_tests;
mod bus;
mod dma;
mod fdc;
mod isa_tests;
mod late_post;
mod mda;
mod memory;
mod pic;
mod pit;
mod ppi;

use bf_wasm::engine::{Machine, Program, Stop};
use bus::Request;
use memory::{BusStop, Memory};
use serde::Deserialize;
use std::io::Read;
use std::ops::{BitAnd, BitOr};
use std::{env, error::Error, fs, io};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

// Tape layout in 8088.bfm. Register bits and address lines are LSB-first.
const RESET: usize = 0;
const STATUS: usize = 1;
const QUEUE_COUNT: usize = 3;
const QUEUE_START: usize = 4;
const STEP_COUNT: usize = 11;
const PORT_LOW: usize = 18;
const PORT_HIGH: usize = 19;
const PORT_VALUE: usize = 20;
const CPU_CLOCK: usize = 23;
const CPU_CLOCK_HIGH: usize = 24;
const IRQ_POLL: usize = 28;
const DMA_ACTIVE: usize = 33;
const PF_LEFT: usize = 40;
const CORE_HEADER: usize = 70;
const STRIDE: usize = 31;
const AX: usize = 0;
const CS: usize = 1;
const IP: usize = 2;
const FLAGS: usize = 3;
const BX: usize = 12;
const DS: usize = 13;
const DX: usize = 16;
const SP: usize = 17;
const SS: usize = 18;
const ES: usize = 19;
const CX: usize = 21;
const BP: usize = 22;
const SI: usize = 23;
const DI: usize = 24;
const CORE_CELLS: usize = CORE_HEADER + 20 * STRIDE;
// Use the character-by-character oracle on actual low-address captures.
const LITERAL_MAX_ADDRESS: u32 = 0x03FF;
const STEP_BUDGET: u64 = 8_000_000;
const BIOS_CHECKSUM_DISPATCH_BUDGET: u64 = 1_500_000_000;
const RAM_CLEAR_DISPATCH_BUDGET: u64 = 1_500_000_000;
const ONBOARD_RAM: u32 = 16 * 1024;
const RAM_GUARD: u8 = 0xC3;
const LITERAL_STEP_BUDGET: u64 = 100_000_000;
const LITERAL_BATCH_STEP_BUDGET: u64 = 400_000_000;

type Core = [u16; CORE_CELLS];

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
struct Registers {
    ax: u16,
    bx: u16,
    cx: u16,
    bp: u16,
    si: u16,
    di: u16,
    cs: u16,
    ds: u16,
    dx: u16,
    es: u16,
    ss: u16,
    sp: u16,
    ip: u16,
    flags: u16,
}

#[derive(Debug, Deserialize)]
struct Snapshot {
    regs: Registers,
    ram: Vec<(u32, u8)>,
    queue: Vec<u8>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RegisterDelta {
    ax: Option<u16>,
    ip: Option<u16>,
    flags: Option<u16>,
}

#[derive(Deserialize)]
struct FinalState {
    regs: RegisterDelta,
    ram: Vec<(u32, u8)>,
}

#[derive(Deserialize)]
struct Capture {
    idx: u32,
    bytes: Vec<u8>,
    initial: Snapshot,
    #[serde(rename = "final")]
    final_state: FinalState,
}

#[derive(Debug, PartialEq, Eq)]
struct Outcome {
    regs: Registers,
    queue: Vec<u8>,
    status: u16,
}

fn drive_bits(tape: &mut Core, lane: usize, value: u16) {
    for bit in 0..16 {
        tape[CORE_HEADER + bit * STRIDE + lane] = (value >> bit) & 1;
    }
}

fn sample_bits(tape: &[u16], lane: usize, width: usize) -> u32 {
    (0..width)
        .map(|bit| {
            let value = tape[CORE_HEADER + bit * STRIDE + lane];
            assert!(value <= 1, "non-binary cell in lane {lane}, row {bit}");
            u32::from(value) << bit
        })
        .sum()
}

// Captured test state keeps the CPU tape and motherboard bytes separate.
struct TestState {
    core: Core,
    memory: Memory,
}

impl std::ops::Deref for TestState {
    type Target = [u16];
    fn deref(&self) -> &[u16] {
        &self.core
    }
}

struct TestMachine {
    cpu: Machine,
    memory: Memory,
}

impl TestMachine {
    fn new(core: Core, ram: &[(u32, u8)]) -> Result<Self> {
        let (memory, cpu) = Memory::initialize(core, ram)?;
        Ok(Self { cpu, memory })
    }

    fn snapshot(&mut self) -> TestState {
        TestState {
            core: self.cpu.tape().try_into().unwrap(),
            memory: self.memory.clone(),
        }
    }

    fn restore(state: &TestState) -> Result<Self> {
        let mut cpu = Machine::new(CORE_CELLS)?;
        cpu.tape_mut().copy_from_slice(&state.core);
        Ok(Self {
            cpu,
            memory: state.memory.clone(),
        })
    }

    fn run(&mut self, program: &Program, budget: u64) -> Result<BusStop> {
        self.memory
            .run(&mut self.cpu, budget, |m, b| Ok(m.run(program, b)?))
    }
}

impl std::ops::Deref for TestMachine {
    type Target = Machine;
    fn deref(&self) -> &Machine {
        &self.cpu
    }
}
impl std::ops::DerefMut for TestMachine {
    fn deref_mut(&mut self) -> &mut Machine {
        &mut self.cpu
    }
}

struct Literal {
    code: Vec<u8>,
    jumps: Vec<usize>,
    step_budget: u64,
}

impl Literal {
    fn parse(source: &str, step_budget: u64) -> Result<Self> {
        let code: Vec<_> = source
            .bytes()
            .filter(|c| !c.is_ascii_whitespace())
            .collect();
        let mut jumps = vec![0; code.len()];
        let mut opens = Vec::new();
        for (pc, byte) in code.iter().enumerate() {
            match byte {
                b'[' => opens.push(pc),
                b']' => {
                    let open = opens.pop().ok_or("unmatched closing bracket")?;
                    jumps[open] = pc;
                    jumps[pc] = open;
                }
                b'+' | b'-' | b'<' | b'>' | b',' | b'.' => {}
                _ => return Err(format!("unexpected command at offset {pc}").into()),
            }
        }
        if !opens.is_empty() {
            return Err("unmatched opening bracket".into());
        }
        Ok(Self {
            code,
            jumps,
            step_budget,
        })
    }

    fn execute(&self, core: Core, ram: &[(u32, u8)]) -> Result<TestState> {
        let mut tape = core;
        let mut memory = Memory::new(ram);
        let (mut pc, mut pointer) = (0, 0usize);
        for _ in 0..self.step_budget {
            match self.code.get(pc) {
                None if pointer == 0 && memory.bus.idle() => {
                    return Ok(TestState { core: tape, memory })
                }
                None => return Err(format!("finished at tape cell {pointer}").into()),
                Some(b'.') => {
                    if memory.output(tape[pointer] as u8, &mut |_| {})?.is_some() {
                        return Err("unexpected device request in CPU-only test".into());
                    }
                }
                Some(b',') => tape[pointer] = u16::from(memory.bus.receive()?),
                Some(b'+') => tape[pointer] = tape[pointer].wrapping_add(1),
                Some(b'-') => tape[pointer] = tape[pointer].wrapping_sub(1),
                Some(b'>') if pointer + 1 < tape.len() => pointer += 1,
                Some(b'<') if pointer > 0 => pointer -= 1,
                Some(b'<' | b'>') => return Err("pointer left the tape".into()),
                Some(b'[') if tape[pointer] == 0 => pc = self.jumps[pc],
                Some(b']') if tape[pointer] != 0 => pc = self.jumps[pc],
                Some(b'[' | b']') => {}
                _ => unreachable!("validated program"),
            }
            pc += 1;
        }
        Err(format!("literal run exceeded budget at PC {pc}, tape cell {pointer}").into())
    }

    fn run(&self, core: Core, ram: &[(u32, u8)]) -> Result<Core> {
        let tape = self.execute(core, ram)?;
        tape.memory.verify(ram);
        Ok(tape[..CORE_CELLS].try_into()?)
    }
}

fn execute_optimized(program: &Program, core: Core, ram: &[(u32, u8)]) -> Result<TestMachine> {
    let mut machine = TestMachine::new(core, ram)?;
    match machine.run(program, STEP_BUDGET)? {
        BusStop::Halted if machine.pointer() == 0 => Ok(machine),
        stop => Err(format!("unexpected stop {stop:?} at cell {}", machine.pointer()).into()),
    }
}

fn verify_unseeded_ram(tape: &TestState, ram: &[(u32, u8)]) {
    let observed = tape
        .memory
        .bytes()
        .iter()
        .filter(|&&byte| byte != 0)
        .count();
    let initialized = ram.iter().filter(|&&(_, byte)| byte != 0).count();
    assert_eq!(observed, initialized, "an unseeded RAM byte changed");
}

fn run_optimized(
    program: &Program,
    core: Core,
    ram: &[(u32, u8)],
    check_unseeded_ram: bool,
) -> Result<Core> {
    let mut machine = execute_optimized(program, core, ram)?;
    let tape = &machine.snapshot();
    tape.memory.verify(ram);
    if check_unseeded_ram {
        verify_unseeded_ram(tape, ram);
    }
    Ok(tape[..CORE_CELLS].try_into()?)
}

fn initial_core(initial: &Snapshot, reset: bool) -> Core {
    let mut tape = [0; CORE_CELLS];
    let regs = initial.regs;
    for (lane, value) in [
        (AX, regs.ax),
        (BX, regs.bx),
        (CX, regs.cx),
        (BP, regs.bp),
        (SI, regs.si),
        (DI, regs.di),
        (CS, regs.cs),
        (DS, regs.ds),
        (DX, regs.dx),
        (ES, regs.es),
        (SS, regs.ss),
        (SP, regs.sp),
        (IP, regs.ip),
        (FLAGS, regs.flags),
    ] {
        drive_bits(&mut tape, lane, value);
    }
    assert!(initial.queue.len() <= 4);
    tape[RESET] = u16::from(reset);
    tape[QUEUE_COUNT] = initial.queue.len() as u16;
    for (index, &value) in initial.queue.iter().enumerate() {
        tape[QUEUE_START + index] = u16::from(value);
    }
    tape
}

fn outcome(tape: &[u16]) -> Result<Outcome> {
    let regs = Registers {
        ax: sample_bits(tape, AX, 16) as u16,
        bx: sample_bits(tape, BX, 16) as u16,
        cx: sample_bits(tape, CX, 16) as u16,
        bp: sample_bits(tape, BP, 16) as u16,
        si: sample_bits(tape, SI, 16) as u16,
        di: sample_bits(tape, DI, 16) as u16,
        cs: sample_bits(tape, CS, 16) as u16,
        ds: sample_bits(tape, DS, 16) as u16,
        dx: sample_bits(tape, DX, 16) as u16,
        es: sample_bits(tape, ES, 16) as u16,
        ss: sample_bits(tape, SS, 16) as u16,
        sp: sample_bits(tape, SP, 16) as u16,
        ip: sample_bits(tape, IP, 16) as u16,
        flags: sample_bits(tape, FLAGS, 16) as u16,
    };
    assert!(tape[QUEUE_COUNT] <= 4);
    let queue = tape[QUEUE_START..QUEUE_START + usize::from(tape[QUEUE_COUNT])]
        .iter()
        .map(|&byte| u8::try_from(byte))
        .collect::<std::result::Result<_, _>>()?;
    Ok(Outcome {
        regs,
        queue,
        status: tape[STATUS],
    })
}

fn step(
    initial: &Snapshot,
    reset: bool,
    run: impl FnOnce(Core, &[(u32, u8)]) -> Result<Core>,
) -> Result<Outcome> {
    let core = run(initial_core(initial, reset), &initial.ram)?;
    if core[STATUS] == 1 {
        assert_ne!(
            cpu_clock(|i| core[i]),
            0,
            "retired in zero clocks at {:04X}:{:04X}, initial queue {:02X?}",
            initial.regs.cs,
            initial.regs.ip,
            initial.queue
        );
    }
    outcome(&core)
}

fn check_hardware<'a>(
    cases: impl IntoIterator<Item = &'a Capture>,
    run: impl Fn(&Snapshot, bool) -> Result<Outcome>,
) -> Result<()> {
    for case in cases {
        let initial = &case.initial;
        let changes = &case.final_state.regs;
        let before = initial.regs;
        let outcome =
            run(initial, false).map_err(|error| format!("capture {}: {error}", case.idx))?;
        let expected = Registers {
            ax: changes.ax.unwrap_or(before.ax),
            ip: changes.ip.unwrap_or(before.ip),
            flags: changes.flags.unwrap_or(before.flags),
            ..before
        };
        assert_eq!(outcome.status, 1, "capture {} did not retire", case.idx);
        assert_eq!(outcome.regs, expected, "capture {} CPU state", case.idx);
        assert!(
            case.final_state.ram.is_empty(),
            "capture {} specifies a memory write",
            case.idx
        );

        // Verify consumption of supplied bytes. The hardware snapshots include additional
        // prefetch events, so their final queue is not a conformance assertion here.
        assert_eq!(
            outcome.queue,
            initial.queue.get(case.bytes.len()..).unwrap_or_default(),
            "capture {} dequeue",
            case.idx
        );
    }
    Ok(())
}

fn check_high_addresses(run: impl Fn(&Snapshot, bool) -> Result<Outcome>) -> Result<()> {
    for (ax, result, changed_flags) in [(0x7FFF, 0x8000, 0x0894), (0xFFFF, 0, 0x0054)] {
        for carry in [0, 1] {
            let regs = Registers {
                ax,
                cs: 0xFFFF,
                ip: 0xFFFF,
                flags: 0xF202 | carry,
                ..Registers::default()
            };
            let initial = Snapshot {
                regs,
                ram: vec![(0x0FFEF, 0x40)],
                queue: vec![],
            };
            let actual = run(&initial, false)?;
            assert_eq!(
                actual,
                Outcome {
                    regs: Registers {
                        ax: result,
                        ip: 0,
                        flags: regs.flags | changed_flags,
                        ..regs
                    },
                    queue: vec![],
                    status: 1,
                }
            );
        }
    }

    let regs = Registers {
        ax: 0,
        cs: 0,
        ip: 0,
        flags: 0xF002,
        ..Registers::default()
    };
    let mut initial = Snapshot {
        regs,
        ram: vec![(0xFFFF0, 0x40)],
        queue: vec![],
    };
    let actual = run(&initial, true)?;
    assert_eq!(
        actual,
        Outcome {
            regs: Registers {
                ax: 1,
                cs: 0xFFFF,
                ip: 1,
                ..regs
            },
            queue: vec![],
            status: 1,
        }
    );

    initial.ram[0].1 = 0xFE;
    initial.ram.push((0xFFFF1, 0xD0)); // reserved FE /2
    let actual = run(&initial, true)?;
    assert_eq!(
        actual,
        Outcome {
            regs: Registers {
                cs: 0xFFFF,
                ip: 2,
                ..regs
            },
            queue: vec![],
            status: 2,
        }
    );

    for (ip, address) in [(0x000F, 0xF_FFFF), (0x0010, 0)] {
        let regs = Registers {
            cs: 0xFFFF,
            ip,
            ..regs
        };
        let initial = Snapshot {
            regs,
            ram: vec![(address, 0x40)],
            queue: vec![],
        };
        assert_eq!(
            run(&initial, false)?,
            Outcome {
                regs: Registers {
                    ax: 1,
                    ip: ip + 1,
                    ..regs
                },
                queue: vec![],
                status: 1,
            }
        );
    }

    Ok(())
}

fn check_prefetch(run: impl Fn(&Snapshot, bool) -> Result<Outcome>) -> Result<()> {
    let regs = Registers {
        ax: 0,
        cs: 0,
        ip: 0,
        flags: 0xF002,
        ..Registers::default()
    };
    let initial = Snapshot {
        regs,
        ram: vec![(0, 0x90)],
        queue: vec![0x40, 0xCC],
    };
    let actual = run(&initial, false)?;
    assert_eq!(
        actual,
        Outcome {
            regs: Registers {
                ax: 1,
                ip: 1,
                ..regs
            },
            queue: vec![0xCC],
            status: 1,
        }
    );
    Ok(())
}

fn register(machine: &Machine, lane: usize) -> u16 {
    (0..16).fold(0, |value, bit| {
        value | machine.read_cell(CORE_HEADER + bit * STRIDE + lane) << bit
    })
}

// Fixture placement and expected values for checks against the BF bus.
fn physical(segment: u16, offset: u16) -> u32 {
    ((u32::from(segment) << 4) + u32::from(offset)) & 0xF_FFFF
}

/// Exercise the assembled CPU and observe the address lines on every bus cycle.
fn check_biu(program: &Program) -> Result<()> {
    let code = [
        0xA3, 0xFF, 0xFF, // MOV [FFFFh],AX
        0xB8, 0x00, 0x00, // MOV AX,0
        0xA1, 0xFF, 0xFF, // MOV AX,[FFFFh]
        0x26, 0xA2, 0x0B, 0x00, // MOV ES:[000Bh],AL writes the next opcode
        0x90, // becomes INC AX
    ];
    let regs = Registers {
        ax: 0xBA40,
        cs: 0xFFFF,
        ip: 0x000E,
        ds: 0xFFFF,
        es: 0,
        flags: 0xF203,
        ..Registers::default()
    };
    let mut ram = vec![(0x0FFF0, 0xA5), (0xFFFF1, 0x5A)];
    for (i, byte) in code.into_iter().enumerate() {
        ram.push((physical(regs.cs, regs.ip + i as u16), byte));
    }
    let initial = Snapshot {
        regs,
        ram,
        queue: vec![],
    };
    let mut core = initial_core(&initial, false);
    core[STEP_COUNT] = 5;
    let (mut memory, mut machine) = Memory::initialize(core, &initial.ram)?;
    let mut cycles = Vec::new();
    let stop = memory.run_observed(
        &mut machine,
        STEP_BUDGET,
        |m, b| Ok(m.run(program, b)?),
        |request| match request {
            Request::Read(address) => cycles.push((false, address)),
            Request::Write(address, _) => cycles.push((true, address)),
            Request::Device(..) => panic!("unexpected device request"),
        },
    )?;
    assert_eq!(stop, BusStop::Halted);
    let read = false;
    let write = true;
    assert_eq!(
        cycles,
        [
            (read, 0xFFFFE),
            (read, 0xFFFFF),
            (read, 0), // CS:IP crosses 1 MiB
            (write, 0x0FFEF),
            (write, 0xFFFF0), // DS:FFFF then DS:0000
            (read, 1),
            (read, 2),
            (read, 3),
            (read, 4),
            (read, 5),
            (read, 6),
            (read, 0x0FFEF),
            (read, 0xFFFF0),
            (read, 7),
            (read, 8),
            (read, 9),
            (read, 10),
            (write, 11),
            (read, 11), // ES:000B aliases CS:001B
        ]
    );
    assert_eq!(
        outcome(machine.tape())?,
        Outcome {
            regs: Registers {
                ax: 0xBA41,
                ip: 0x1C,
                flags: 0xF287,
                ..regs
            },
            status: 1,
            queue: vec![],
        }
    );
    memory.verify(&[
        (0x0FFEF, 0x40),
        (0xFFFF0, 0xBA),
        (11, 0x40),
        (0x0FFF0, 0xA5),
        (0xFFFF1, 0x5A),
    ]);
    println!("PASS: BF BIU drove A0..A19 for opcode fetches, wrapped word transfers and a self-modifying segment alias");
    Ok(())
}

// Keep a DMA request pending, including across both bytes and both halves of
// a memory XCHG. Observe the actual BIU strobes through the host bus adapter.
fn check_locked_bus(program: &Program) -> Result<()> {
    let initial = Snapshot {
        regs: Registers {
            ax: 0x4567,
            bx: 0x200,
            ..Registers::default()
        },
        queue: vec![0x87, 0x07, 0x90], // XCHG [BX],AX then NOP
        ram: vec![(0x200, 0xAB), (0x201, 0x89)],
    };
    let mut core = initial_core(&initial, false);
    core[STEP_COUNT] = 2;
    core[DMA_ACTIVE] = 1;
    let (mut memory, mut machine) = Memory::initialize(core, &initial.ram)?;
    let mut operand_cycles = Vec::new();
    let mut grants = 0;
    loop {
        let stop = memory.run_observed(
            &mut machine,
            STEP_BUDGET,
            |m, b| Ok(m.run(program, b)?),
            |request| match request {
                Request::Read(address @ (0x200..=0x201)) => {
                    operand_cycles.push((false, address, grants))
                }
                Request::Write(address @ (0x200..=0x201), _) => {
                    operand_cycles.push((true, address, grants))
                }
                _ => {}
            },
        )?;
        let Some((access, _)) = stop.device()? else {
            break;
        };
        assert_eq!(access, DeviceAccess::BusGrant);
        grants += 1;
        memory.bus.answer(&[1, 0]);
    }
    let first = operand_cycles.first().unwrap().2;
    assert!(first > 0 && grants > first);
    assert_eq!(
        operand_cycles,
        [
            (false, 0x200, first),
            (false, 0x201, first),
            (true, 0x200, first),
            (true, 0x201, first)
        ]
    );
    assert_eq!(register(&machine, AX), 0x89AB);
    memory.verify(&[(0x200, 0x67), (0x201, 0x45)]);
    println!("PASS: active DMA waited through the locked read and write of a word XCHG");
    Ok(())
}

/// A long register shift fills the four-byte queue. STOSB replaces INC AX
/// with DEC AX. The queued INC runs once, then a taken jump fetches the DEC.
fn check_live_prefetch(program: &Program) -> Result<()> {
    for (cs, ip) in [(0xFFFF, 0x000Du16), (0x1000, 0xFFFDu16)] {
        let target = ip.wrapping_add(3);
        let regs = Registers {
            cs,
            ip,
            es: cs,
            di: target,
            ax: 0x48,
            cx: 8,
            dx: 0xFF00,
            flags: 0xF002,
            ..Registers::default()
        };
        let code = [0xD3, 0xEA, 0xAA, 0x40, 0xEB, 0xFD, 0x90, 0x90, 0x90, 0x90];
        let ram = code
            .iter()
            .enumerate()
            .map(|(i, &byte)| (physical(cs, ip.wrapping_add(i as u16)), byte))
            .collect();
        let initial = Snapshot {
            regs,
            queue: vec![],
            ram,
        };
        for (steps, expected_ax) in [(1, 0x48), (3, 0x49), (5, 0x48)] {
            let mut core = initial_core(&initial, false);
            core[STEP_COUNT] = steps;
            let (mut memory, mut machine) = Memory::initialize(core, &initial.ram)?;
            let stop = memory.run(&mut machine, STEP_BUDGET, |m, b| Ok(m.run(program, b)?))?;
            assert_eq!(stop, BusStop::Halted);
            let state = outcome(machine.tape())?;
            assert_eq!(state.status, 1);
            assert_eq!(state.regs.ax, expected_ax);
            assert_eq!(state.regs.dx, 0x00FF);
            if steps == 1 {
                assert_eq!(state.queue, code[2..6]);
                // Two demand fetches plus the shift's 8 + 4*CL nominal clocks.
                assert_eq!(cpu_clock(|i| machine.read_cell(i)), 48);
            } else {
                memory.verify(&[(physical(cs, target), 0x48)]);
                assert_eq!(state.regs.ip, target.wrapping_add(1));
            }
        }
    }
    println!("PASS: live BF prefetch fills four slots, preserves a queued opcode across a store and refetches after JMP across both address wraps");
    Ok(())
}

/// STOSB prefetches the following opcode before its store. Placing the
/// modified byte one instruction later makes the store win instead. Save at
/// the T3 sample in both orders, then change RAM before the EU uses the byte.
fn check_inflight_checkpoint(program: &Program) -> Result<()> {
    for (target, sample_clock, sampled_byte, final_ax, final_byte) in
        [(3u16, 17, 0x40, 0x49, 0x48), (4u16, 27, 0x48, 0x47, 0x90)]
    {
        let address = u32::from(target);
        let initial = Snapshot {
            regs: Registers {
                di: target,
                flags: 0xF002,
                ..Registers::default()
            },
            queue: vec![],
            ram: vec![
                (0, 0xE4),
                (1, 0x08),
                (2, 0xAA),
                (3, if target == 3 { 0x40 } else { 0x90 }),
                (4, 0x40),
                (5, 0x90),
                (6, 0x90),
            ],
        };
        let mut core = initial_core(&initial, false);
        core[STEP_COUNT] = target; // IN, STOSB, optional NOP, modified opcode.
        core[CPU_CLOCK] = 0xFFFC;
        core[CPU_CLOCK_HIGH] = 0xFFFF;
        let (mut memory, mut machine) = Memory::initialize(core, &initial.ram)?;
        let run = |memory: &mut Memory, m: &mut Machine| {
            memory.run(m, STEP_BUDGET, |m, b| Ok(m.run(program, b)?))
        };
        let stop = run(&mut memory, &mut machine)?;
        assert_eq!(stop.device()?, Some((DeviceAccess::Read(8), 13)));
        assert_eq!(cpu_clock(|i| machine.read_cell(i)), 13); // 17 clocks across wrap
        assert_eq!(outcome(machine.tape())?.queue, [0xAA]);
        assert_eq!(machine.read_cell(PF_LEFT), 0);
        memory.bus.answer(&[0, 0x48]);
        let mut saw_opcode = false;
        loop {
            match machine.run(program, STEP_BUDGET)? {
                Stop::Output(b) => assert!(memory
                    .output(b, &mut |request| {
                        saw_opcode |= request == Request::Read(address);
                    })?
                    .is_none()),
                Stop::Input if saw_opcode => break,
                Stop::Input => machine.provide_input(memory.bus.receive()?)?,
                stop => {
                    return Err(format!("expected opcode read at {address}, got {stop:?}").into())
                }
            }
        }
        assert_eq!(cpu_clock(|i| machine.read_cell(i)), sample_clock);
        assert_eq!(machine.read_cell(PF_LEFT), 1);
        memory.verify(&[(address, sampled_byte)]);
        memory.write(address, 0x90);
        let mut saved = Vec::new();
        machine.write_checkpoint(program, &mut saved)?;
        let mut resumed = Machine::read_checkpoint(program, saved.as_slice(), machine.tape_len())?;
        resumed.provide_input(memory.bus.receive()?)?;
        assert_eq!(run(&mut memory, &mut resumed)?, BusStop::Halted);
        assert_eq!(resumed.read_cell(STATUS), 1);
        assert_eq!(register(&resumed, AX), final_ax);
        memory.verify(&[(address, final_byte)]);
    }
    println!("PASS: checkpoints preserved the sampled opcode on both sides of a guest store across clock wrap");
    Ok(())
}

// An independent arithmetic oracle for the directed inputs. Hardware
// captures supply FLAGS directly in the separate conformance check.
fn cmp_flags(before: u16, left: u8, right: u8) -> u16 {
    let result = left.wrapping_sub(right);
    let mut flags = before & !0x08D5;
    flags |= u16::from(left < right);
    flags |= u16::from(result.count_ones() % 2 == 0) << 2;
    flags |= u16::from((left & 15) < (right & 15)) << 4;
    flags |= u16::from(result == 0) << 6;
    flags |= u16::from(result >> 7) << 7;
    let signed_result = i16::from(left as i8) - i16::from(right as i8);
    flags |= u16::from(i8::try_from(signed_result).is_err()) << 11;
    flags
}

fn check_cmp_case(
    run: impl Fn(&Snapshot, bool) -> Result<Outcome>,
    regs: Registers,
    displacement: u16,
    left: u8,
    right: u8,
    queued: usize,
) -> Result<()> {
    let [low, high] = displacement.to_le_bytes();
    let bytes = [0x80, 0xBF, low, high, right];
    let mut ram: Vec<_> = bytes
        .iter()
        .enumerate()
        .map(|(index, &byte)| {
            // Overwrite queued bytes in RAM to prove their queued copies win.
            let byte = if index < queued { 0x90 } else { byte };
            (physical(regs.cs, regs.ip.wrapping_add(index as u16)), byte)
        })
        .collect();
    let operand = physical(regs.ds, regs.bx.wrapping_add(displacement));
    assert!(ram.iter().all(|&(location, _)| location != operand));
    ram.push((operand, left));
    let initial = Snapshot {
        regs,
        ram,
        queue: bytes[..queued].to_vec(),
    };

    let actual = run(&initial, false)?;
    assert_eq!(actual, Outcome {
        regs: Registers {
            ip: regs.ip.wrapping_add(5),
            flags: cmp_flags(regs.flags, left, right),
            ..regs
        },
        queue: Vec::new(),
        status: 1,
    }, "CMP {regs:?}, displacement={displacement:04X}, operand={left:02X}, immediate={right:02X}, queued={queued}");
    Ok(())
}

fn check_cmp_directed(run: impl Fn(&Snapshot, bool) -> Result<Outcome>) -> Result<()> {
    let mut regs = Registers {
        ax: 0xCAFE,
        bx: 0x7F80,
        cs: 1,
        ds: 1,
        ip: 0x10,
        flags: 0xFAD7,
        ..Registers::default()
    };
    // The named instruction addresses DS:0008 after the BX addition wraps.
    check_cmp_case(&run, regs, 0x8088, 0xBF, 0xBF, 0)?;
    check_cmp_case(&run, regs, 0x8088, 0x3F, 0xBF, 4)?;
    check_cmp_case(&run, regs, 0x8088, 0xBE, 0xBF, 0)?;
    // Exercise the opposite signed overflow, auxiliary borrow, and zero parity.
    check_cmp_case(&run, regs, 0x8088, 0x80, 0x01, 2)?;
    check_cmp_case(&run, regs, 0x8088, 0x00, 0x01, 0)?;
    // Change both DS and BX, use a different displacement and immediate.
    regs.ds = 3;
    regs.bx = 0x00E4;
    check_cmp_case(&run, regs, 0xFF21, 0xF0, 0x10, 3)?;

    // 80 BE uses BP and defaults to SS. The old decoder stopped here.
    let offset = regs.bp.wrapping_add(0x1234);
    let initial = Snapshot {
        regs,
        queue: vec![0x80, 0xBE, 0x34, 0x12],
        ram: vec![
            (physical(regs.cs, regs.ip.wrapping_add(4)), 1),
            (physical(regs.ss, offset), 0x80),
        ],
    };
    assert_eq!(
        run(&initial, false)?,
        Outcome {
            regs: Registers {
                ip: regs.ip.wrapping_add(5),
                flags: cmp_flags(regs.flags, 0x80, 1),
                ..regs
            },
            queue: vec![],
            status: 1,
        }
    );
    Ok(())
}

fn check_cmp_address_wrap(run: impl Fn(&Snapshot, bool) -> Result<Outcome>) -> Result<()> {
    let regs = Registers {
        ax: 0xCAFE,
        bx: 0x7F98,
        cs: 2,
        ds: 0xFFFF,
        ip: 0xFFFD,
        flags: 0xFAD7,
        ..Registers::default()
    };
    // IP crosses FFFF. BX+8088 wraps to 0020, and FFFF:0020 wraps to 00010.
    check_cmp_case(run, regs, 0x8088, 0x00, 0xBF, 0)
}

// The smoke program has the published boot path's instruction sequence
// with its data offset and stack moved into a small literal-interpreter tape.
fn smoke_bootstrap() -> [u8; 0x4D] {
    let mut bytes = [0; 0x4D];
    bytes[..2].copy_from_slice(&[0xEB, 0x2F]);
    bytes[6..8].copy_from_slice(&0x6000u16.to_le_bytes());
    bytes[0x31..].copy_from_slice(&[
        0xFA, // CLI
        0x8C, 0xC8, // MOV AX,CS
        0x8E, 0xD8, // MOV DS,AX
        0xBA, 0x00, 0x00, // MOV DX,0
        0x8E, 0xD2, // MOV SS,DX
        0xBC, 0x20, 0x01, // MOV SP,0120
        0xFB, // STI
        0xA1, 0x06, 0x00, // MOV AX,[0006]
        0x8E, 0xD8, // MOV DS,AX
        0x8E, 0xC0, // MOV ES,AX
        0xBA, 0x00, 0x00, // MOV DX,0
        0x8B, 0xC2, // MOV AX,DX
        0xCD, 0x13, // INT 13
    ]);
    bytes
}

type Ram = [(u32, u8)];

fn verify_bootstrap(
    run: impl Fn(Core, &Ram) -> Result<TestState>,
    bytes: &[u8],
    cs: u16,
    entry: u16,
    stack: u16,
) -> Result<()> {
    let mut ram: Vec<_> = bytes
        .iter()
        .enumerate()
        .map(|(offset, &byte)| (physical(cs, entry.wrapping_add(offset as u16)), byte))
        .collect();
    // IBM 5150 diskette vector, normally installed by POST.
    ram.extend([(0x4C, 0x59), (0x4D, 0xEC), (0x4E, 0), (0x4F, 0xF0)]);
    // Seed the frame and guard bytes to detect wrong addresses or byte order.
    for location in stack - 7..stack {
        ram.push((u32::from(location), 0xCC));
    }
    let initial = Snapshot {
        regs: Registers {
            ax: 0x1234,
            bx: 0x7C00,
            cs,
            ds: 0x40,
            dx: 0x4567,
            es: 0x20,
            ss: 0x30,
            sp: 0x100,
            ip: entry,
            flags: 0xF296,
            ..Registers::default()
        },
        ram,
        queue: vec![],
    };

    let load_segment = u16::from_le_bytes([bytes[6], bytes[7]]);
    let before_interrupt = Registers {
        ax: 0,
        dx: 0,
        ds: load_segment,
        es: load_segment,
        ss: 0,
        sp: stack,
        ip: entry + 0x4B,
        ..initial.regs
    };
    let mut core = initial_core(&initial, false);
    core[STEP_COUNT] = 13;
    let tape = run(core, &initial.ram)?;
    assert_eq!(tape[STEP_COUNT], 0);
    assert_eq!(
        outcome(&tape)?,
        Outcome {
            regs: before_interrupt,
            queue: vec![],
            status: 1
        }
    );
    tape.memory.verify(&initial.ram);
    verify_unseeded_ram(&tape, &initial.ram);

    core[STEP_COUNT] = 14;
    let tape = run(core, &initial.ram)?;
    assert_eq!(tape[STEP_COUNT], 0);
    assert_eq!(
        outcome(&tape)?,
        Outcome {
            regs: Registers {
                cs: 0xF000,
                ip: 0xEC59,
                sp: stack - 6,
                flags: 0xF096,
                ..before_interrupt
            },
            queue: vec![],
            status: 1,
        }
    );

    let mut expected_ram = initial.ram;
    let frame = [entry + 0x4D, cs, 0xF296];
    for (index, byte) in frame.into_iter().flat_map(u16::to_le_bytes).enumerate() {
        let address = u32::from(stack - 6) + index as u32;
        expected_ram
            .iter_mut()
            .find(|(location, _)| *location == address)
            .unwrap()
            .1 = byte;
    }
    tape.memory.verify(&expected_ram);
    verify_unseeded_ram(&tape, &expected_ram);
    Ok(())
}

fn check_backward_jump(run: impl Fn(&Snapshot, bool) -> Result<Outcome>) -> Result<()> {
    let initial = Snapshot {
        regs: Registers {
            ip: 0x30,
            flags: 0xF202,
            ..Registers::default()
        },
        ram: vec![],
        queue: vec![0xEB, 0xFC, 0xFA, 0xFB],
    };
    assert_eq!(
        run(&initial, false)?,
        Outcome {
            regs: Registers {
                ip: 0x2E,
                ..initial.regs
            },
            queue: vec![],
            status: 1,
        }
    );
    Ok(())
}

fn check_word_wrap(step_program: &Program) -> Result<()> {
    let load = Snapshot {
        regs: Registers {
            ds: 0x10,
            ip: 0x20,
            ..Registers::default()
        },
        ram: vec![
            (0x20, 0xA1),
            (0x21, 0xFF),
            (0x22, 0xFF),
            (0x100FF, 0x34),
            (0x100, 0x12),
            (0x10100, 0xCC),
        ],
        queue: vec![],
    };
    let actual = step(&load, false, |core, ram| {
        run_optimized(step_program, core, ram, true)
    })?;
    assert_eq!(
        actual,
        Outcome {
            regs: Registers {
                ax: 0x1234,
                ip: 0x23,
                ..load.regs
            },
            queue: vec![],
            status: 1,
        },
        "the high byte of a word at DS:FFFF comes from DS:0000"
    );

    let initial = Snapshot {
        regs: Registers {
            cs: 0x1234,
            ip: 0xFEEE,
            sp: 1,
            ss: 0x20,
            flags: 0xF3D7,
            ..Registers::default()
        },
        ram: vec![
            (0x204, 0x56),
            (0x205, 0x78),
            (0x206, 0xAB),
            (0x207, 0x34),
            (0x200, 0xCC),
            (0x101FB, 0xCC),
            (0x101FC, 0xCC),
            (0x101FD, 0xCC),
            (0x101FE, 0xCC),
            (0x101FF, 0xCC),
            (0x10200, 0xCC),
        ],
        queue: vec![0xCD, 0x81, 0xFA, 0xFB],
    };
    let mut machine = execute_optimized(step_program, initial_core(&initial, false), &initial.ram)?;
    let tape = &machine.snapshot();
    assert_eq!(
        outcome(tape)?,
        Outcome {
            regs: Registers {
                cs: 0x34AB,
                ip: 0x7856,
                sp: 0xFFFB,
                flags: 0xF0D7,
                ..initial.regs
            },
            queue: vec![],
            status: 1,
        }
    );
    let mut expected = initial.ram;
    expected[4..10].copy_from_slice(&[
        (0x200, 0xF3),
        (0x101FB, 0xF0),
        (0x101FC, 0xFE),
        (0x101FD, 0x34),
        (0x101FE, 0x12),
        (0x101FF, 0xD7),
    ]);
    tape.memory.verify(&expected);
    verify_unseeded_ram(tape, &expected);
    Ok(())
}

fn check_reset_instructions(run: impl Fn(&Snapshot, bool) -> Result<Outcome>) -> Result<()> {
    let far = Snapshot {
        regs: Registers {
            ip: 0x20,
            flags: 0xF246,
            ..Registers::default()
        },
        ram: vec![(0x24, 0x56)],
        queue: vec![0xEA, 0x34, 0x12, 0x78],
    };
    assert_eq!(
        run(&far, false)?,
        Outcome {
            regs: Registers {
                cs: 0x5678,
                ip: 0x1234,
                ..far.regs
            },
            queue: vec![],
            status: 1,
        },
        "the last far-pointer byte must be fetched using the old CS"
    );

    for (opcode, flags, ip, leftover) in [
        (0x73, 0xF002, 0x1E, vec![]),
        (0x73, 0xF003, 0x22, vec![0xFA]),
        (0x75, 0xF002, 0x1E, vec![]),
        (0x75, 0xF042, 0x22, vec![0xFA]),
    ] {
        let branch = Snapshot {
            regs: Registers {
                ip: 0x20,
                flags,
                ..Registers::default()
            },
            ram: vec![],
            queue: vec![opcode, 0xFC, 0xFA],
        };
        assert_eq!(
            run(&branch, false)?,
            Outcome {
                regs: Registers { ip, ..branch.regs },
                queue: leftover,
                status: 1
            }
        );
    }

    for (cx, ax, flags) in [
        (0, 0x8105, 0xFAD7),
        (1, 0x4005, 0xFA13),
        (32, 0x0005, 0xFA56),
    ] {
        let shift = Snapshot {
            regs: Registers {
                ax: 0x8105,
                cx,
                flags: 0xFAD7,
                ..Registers::default()
            },
            ram: vec![],
            queue: vec![0xD2, 0xEC],
        };
        assert_eq!(
            run(&shift, false)?,
            Outcome {
                regs: Registers {
                    ax,
                    flags,
                    ip: 2,
                    ..shift.regs
                },
                queue: vec![],
                status: 1,
            },
            "SHR AH,CL with CL={cx}"
        );
    }
    for (modrm, before, after, flags) in [
        (0xE0, 0x05C0, 0x0580, 0xF293),
        (0xE4, 0x8005, 0x0005, 0xFA57),
    ] {
        let shift = Snapshot {
            regs: Registers {
                ax: before,
                flags: 0xFAD7,
                ..Registers::default()
            },
            ram: vec![],
            queue: vec![0xD0, modrm],
        };
        assert_eq!(
            run(&shift, false)?,
            Outcome {
                regs: Registers {
                    ax: after,
                    flags,
                    ip: 2,
                    ..shift.regs
                },
                queue: vec![],
                status: 1,
            }
        );
    }
    Ok(())
}

fn cold_reset_snapshot(rom: &[u8]) -> Result<Snapshot> {
    if rom.len() != 8192 || &rom[0x1FF5..0x1FFD] != b"04/24/81" {
        return Err("expected the April 24, 1981 IBM 5150 U33 8 KiB ROM".into());
    }
    // Seed the onboard RAM before reset to make each BIOS store observable.
    // The guard marks the upper bound of the tested range in guest RAM.
    let mut ram: Vec<_> = (0..ONBOARD_RAM)
        .map(|address| {
            let byte = match address {
                0x472 => 0xAD,
                0x473 => 0xDE,
                _ => (address % 254 + 1) as u8,
            };
            (address, byte)
        })
        .collect();
    ram.push((ONBOARD_RAM, RAM_GUARD));
    ram.extend(
        rom.iter()
            .enumerate()
            .map(|(index, &byte)| (0xF_E000 + index as u32, byte)),
    );
    Ok(Snapshot {
        // Stale state makes reset initialization and queue invalidation visible.
        regs: Registers {
            cs: 0x1234,
            ip: 0x5678,
            ds: 0xABCD,
            es: 0xBEEF,
            ss: 0x1234,
            flags: 0xFFFF,
            ..Registers::default()
        },
        ram,
        queue: vec![0xFA, 0xFB, 0x40, 0x90],
    })
}

fn verify_cold_reset(
    run: impl Fn(Core, &Ram) -> Result<TestState>,
    initial: &Snapshot,
) -> Result<()> {
    let reset = Registers {
        flags: 0xF002,
        cs: 0xF000,
        ip: 0xE05B,
        ..Registers::default()
    };
    let flags_checked = Registers {
        ax: 0x0080,
        cx: 5,
        flags: 0xF046,
        ip: 0xE08A,
        ..reset
    };
    let ones_checked = Registers {
        ax: 0xFFFF,
        bx: 0xFFFF,
        cx: 0xFFFF,
        dx: 0xFFFF,
        bp: 0xFFFF,
        si: 0xFFFF,
        di: 0xFFFF,
        sp: 0xFFFF,
        ds: 0xFFFF,
        es: 0xFFFF,
        ss: 0xFFFF,
        flags: 0xF047,
        ip: 0xE0A4,
        ..reset
    };
    let cpu_test_done = Registers {
        flags: 0xF046,
        ip: 0xE0B0,
        ..reset
    };
    for (steps, regs) in [
        (1, reset),
        (27, flags_checked),
        (40, ones_checked),
        (57, cpu_test_done),
    ] {
        let mut core = initial_core(initial, true);
        core[STEP_COUNT] = steps;
        let tape = run(core, &initial.ram)?;
        assert_eq!(tape[STEP_COUNT], 0);
        assert_eq!(
            outcome(&tape)?,
            Outcome {
                regs,
                queue: vec![],
                status: 1
            },
            "after {steps} ROM instructions"
        );
        tape.memory.verify(&initial.ram);
        verify_unseeded_ram(&tape, &initial.ram);
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PortWrite {
    port: u16,
    value: u8,
}

fn port_write(read_cell: impl Fn(usize) -> u16) -> Result<PortWrite> {
    let lo = u8::try_from(read_cell(PORT_LOW))?;
    let hi = u8::try_from(read_cell(PORT_HIGH))?;
    Ok(PortWrite {
        port: u16::from_le_bytes([lo, hi]),
        value: u8::try_from(read_cell(PORT_VALUE))?,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DeviceAccess {
    BusGrant,
    Read(u16),
    Write(PortWrite),
    SampleIntr,
    AcknowledgeFirst,
    AcknowledgeVector,
}

enum DeviceReply {
    Complete,
    Input(u8),
    Stop,
}

fn cpu_clock(read_cell: impl Fn(usize) -> u16) -> u32 {
    u32::from(read_cell(CPU_CLOCK)) | (u32::from(read_cell(CPU_CLOCK_HIGH)) << 16)
}

/// Only device ports and interrupt pins cross this boundary. Brainfuck
/// consumes the mailbox replies as port data, an INTR level or a vector.
fn execute_device_io(
    program: &Program,
    core: Core,
    ram: &Ram,
    dispatch_budget: u64,
    service: impl FnMut(DeviceAccess, u32) -> Result<DeviceReply>,
) -> Result<TestMachine> {
    let mut machine = TestMachine::new(core, ram)?;
    resume_device_io(program, &mut machine, dispatch_budget, service)?;
    Ok(machine)
}

fn resume_device_io(
    program: &Program,
    machine: &mut TestMachine,
    dispatch_budget: u64,
    service: impl FnMut(DeviceAccess, u32) -> Result<DeviceReply>,
) -> Result<()> {
    resume_device_io_observed(program, machine, dispatch_budget, service, |_| {})
}

fn resume_device_io_observed(
    program: &Program,
    machine: &mut TestMachine,
    dispatch_budget: u64,
    mut service: impl FnMut(DeviceAccess, u32) -> Result<DeviceReply>,
    mut observe: impl FnMut(Request),
) -> Result<()> {
    let start = machine.dispatches();
    loop {
        let remaining = dispatch_budget.saturating_sub(machine.dispatches() - start);
        let stop = machine.memory.run_observed(
            &mut machine.cpu,
            remaining,
            |m, b| Ok(m.run(program, b)?),
            &mut observe,
        )?;
        let Some((access, clock)) = stop.device()? else {
            return Ok(());
        };
        let takes_byte = matches!(
            access,
            DeviceAccess::Read(_) | DeviceAccess::SampleIntr | DeviceAccess::AcknowledgeVector
        );
        match service(access, clock)? {
            DeviceReply::Complete if !takes_byte => machine.memory.bus.answer(&[0, 0]),
            DeviceReply::Input(byte) if takes_byte => machine.memory.bus.answer(&[0, byte]),
            DeviceReply::Stop => return Ok(()),
            _ => return Err("device response does not match port request".into()),
        }
    }
}

fn next_device_access(
    program: &Program,
    machine: &mut TestMachine,
    budget: u64,
) -> Result<Option<(DeviceAccess, u32)>> {
    machine.run(program, budget)?.device()
}

fn execute_port_io(
    program: &Program,
    core: Core,
    ram: &Ram,
    dispatch_budget: u64,
    mut write: impl FnMut(PortWrite),
) -> Result<TestMachine> {
    execute_device_io(
        program,
        core,
        ram,
        dispatch_budget,
        |access, _| match access {
            DeviceAccess::Write(event) => {
                write(event);
                Ok(DeviceReply::Complete)
            }
            DeviceAccess::Read(port) => Err(format!("unexpected read from port {port:04X}").into()),
            access => Err(format!("unexpected device request {access:?}").into()),
        },
    )
}

fn check_port_output(
    run_plain: impl Fn(Core, &Ram) -> Result<TestState>,
    io_program: &Program,
) -> Result<()> {
    let initial = Snapshot {
        regs: Registers {
            ax: 0x12CD,
            dx: 0xBABE,
            flags: 0xF002,
            ..Registers::default()
        },
        ram: vec![(0, 0xE6), (1, 0xA0), (2, 0xEE), (3, 0x40)],
        queue: vec![],
    };
    let mut core = initial_core(&initial, false);
    core[STEP_COUNT] = 3;
    let tape = run_plain(core, &initial.ram)?;
    assert_eq!(tape[STEP_COUNT], 0);
    assert_eq!(
        outcome(&tape)?,
        Outcome {
            regs: Registers {
                ip: 2,
                ..initial.regs
            },
            queue: vec![],
            status: 3
        }
    );
    assert_eq!(
        port_write(|index| tape[index])?,
        PortWrite {
            port: 0xA0,
            value: 0xCD
        }
    );
    tape.memory.verify(&initial.ram);
    verify_unseeded_ram(&tape, &initial.ram);

    let mut writes = Vec::new();
    let mut machine = execute_port_io(io_program, core, &initial.ram, STEP_BUDGET, |event| {
        writes.push(event)
    })?;
    assert_eq!(
        writes,
        [
            PortWrite {
                port: 0x00A0,
                value: 0xCD
            },
            PortWrite {
                port: 0xBABE,
                value: 0xCD
            },
        ]
    );
    let tape = &machine.snapshot();
    assert_eq!(
        outcome(tape)?,
        Outcome {
            regs: Registers {
                ax: 0x12CE,
                ip: 4,
                ..initial.regs
            },
            queue: vec![],
            status: 1
        }
    );
    assert_eq!(tape[STEP_COUNT], 0);
    tape.memory.verify(&initial.ram);
    verify_unseeded_ram(tape, &initial.ram);
    Ok(())
}

fn check_setup_arithmetic(run: impl Fn(&Snapshot, bool) -> Result<Outcome>) -> Result<()> {
    for (opcode, before, after, flags) in [
        (0x2A, 0xB2FC, 0xB200, 0xF246),
        (0xFE, 0xB27F, 0xB280, 0xFA93),
        (0xFE, 0xB2FF, 0xB200, 0xF257),
    ] {
        let initial = Snapshot {
            regs: Registers {
                ax: before,
                flags: 0xF203,
                ..Registers::default()
            },
            ram: vec![],
            queue: vec![opcode, 0xC0],
        };
        assert_eq!(
            run(&initial, false)?,
            Outcome {
                regs: Registers {
                    ax: after,
                    flags,
                    ip: 2,
                    ..initial.regs
                },
                queue: vec![],
                status: 1
            }
        );
    }
    let near = Snapshot {
        regs: Registers {
            ip: 0x0000,
            flags: 0xF202,
            ..Registers::default()
        },
        ram: vec![],
        queue: vec![0xE9, 0xFC, 0xFF, 0xFA],
    };
    assert_eq!(
        run(&near, false)?,
        Outcome {
            regs: Registers {
                ip: 0xFFFF,
                ..near.regs
            },
            queue: vec![],
            status: 1
        }
    );
    Ok(())
}

fn check_checksum_instructions(run: impl Fn(Core, &Ram) -> Result<TestState>) -> Result<()> {
    // The two consecutive adds use different segments. Both CS prefixes
    // belong to the first instruction, and neither leaks into the second.
    let initial = Snapshot {
        regs: Registers {
            ax: 0x127F,
            bx: 0x10,
            cs: 4,
            ds: 8,
            flags: 0xF002,
            ..Registers::default()
        },
        ram: vec![(0x44, 0x02), (0x45, 0x07), (0x50, 0x01), (0x90, 0x80)],
        queue: vec![0x2E, 0x2E, 0x02, 0x07],
    };
    let mut core = initial_core(&initial, false);
    for (steps, ax, ip, flags) in [(1, 0x1280, 4, 0xF892), (2, 0x1200, 6, 0xF847)] {
        core[STEP_COUNT] = steps;
        let tape = run(core, &initial.ram)?;
        assert_eq!(
            outcome(&tape)?,
            Outcome {
                regs: Registers {
                    ax,
                    ip,
                    flags,
                    ..initial.regs
                },
                queue: vec![],
                status: 1,
            }
        );
        tape.memory.verify(&initial.ram);
        verify_unseeded_ram(&tape, &initial.ram);
    }

    let wrap = Snapshot {
        regs: Registers {
            cx: 0,
            ip: 0x20,
            flags: 0xFAD7,
            ..Registers::default()
        },
        ram: vec![],
        queue: vec![0xE2, 0xFC, 0xFA],
    };
    let mut core = initial_core(&wrap, false);
    core[STEP_COUNT] = 1;
    let tape = run(core, &wrap.ram)?;
    assert_eq!(
        outcome(&tape)?,
        Outcome {
            regs: Registers {
                cx: 0xFFFF,
                ip: 0x1E,
                ..wrap.regs
            },
            queue: vec![],
            status: 1,
        }
    );
    Ok(())
}

fn check_small_checksum(run: impl Fn(Core, &Ram) -> Result<TestState>) -> Result<()> {
    // The ROM loop with a three-byte count and a relocated return stack.
    let code = [
        0xB9, 0x03, 0x00, 0x32, 0xC0, 0x2E, 0x02, 0x07, 0x43, 0xE2, 0xFA, 0x0A, 0xC0, 0xC3,
    ];
    let mut ram: Vec<_> = code
        .into_iter()
        .enumerate()
        .map(|(offset, byte)| (0x40 + offset as u32, byte))
        .collect();
    ram.extend([
        (0x50, 0xAA),
        (0x51, 0xBB),
        (0x90, 0x11),
        (0x91, 0x22),
        (0x92, 0x33),
        (0xC4, 0x22),
        (0xC5, 0),
    ]);
    for (last, al, flags) in [(0x9B, 0, 0xF246), (0x9C, 1, 0xF202)] {
        ram.push((0x52, last));
        let initial = Snapshot {
            regs: Registers {
                ax: 0xA55A,
                bx: 0x10,
                cs: 4,
                ds: 8,
                ss: 0xC,
                sp: 4,
                flags: 0xF203,
                ..Registers::default()
            },
            ram,
            queue: vec![],
        };
        let mut core = initial_core(&initial, false);
        core[STEP_COUNT] = 13;
        let tape = run(core, &initial.ram)?;
        assert_eq!(
            outcome(&tape)?,
            Outcome {
                regs: Registers {
                    ax: 0xA500 | al,
                    bx: 0x13,
                    cx: 0,
                    sp: 6,
                    ip: 0x22,
                    flags,
                    ..initial.regs
                },
                queue: vec![],
                status: 1,
            }
        );
        tape.memory.verify(&initial.ram);
        verify_unseeded_ram(&tape, &initial.ram);
        ram = initial.ram;
        ram.pop();
    }
    Ok(())
}

fn check_bios_checksum(program: &Program, initial: &Snapshot) -> Result<(Core, ppi::SystemPorts)> {
    let at_checksum = Registers {
        ax: 0xF000,
        bx: 0xE000,
        dx: 0x03B8,
        cs: 0xF000,
        ss: 0xF000,
        sp: 0xE016,
        ip: 0xE20B,
        flags: 0xF002,
        ..Registers::default()
    };
    let past_checksum = Registers {
        bx: 0,
        sp: 0xE018,
        ip: 0xE0DA,
        flags: 0xF056,
        ..at_checksum
    };
    let expected_writes = [
        PortWrite {
            port: 0x00A0,
            value: 0x00,
        },
        PortWrite {
            port: 0x0083,
            value: 0x00,
        },
        PortWrite {
            port: 0x0063,
            value: 0x99,
        },
        PortWrite {
            port: 0x0061,
            value: 0xFC,
        },
        PortWrite {
            port: 0x03D8,
            value: 0x00,
        },
        PortWrite {
            port: 0x03B8,
            value: 0x01,
        },
    ];
    // 75 instructions before ROS_CHECKSUM, two to prepare the loop,
    // three per byte, OR and RET, then the caller's JNZ.
    let checksum_steps = 75 + 2 + 3 * 8192 + 2 + 1;
    let mut final_core = [0; CORE_CELLS];
    // Switches select 16 KiB onboard, monochrome, one drive, no expansion.
    let mut switches = ppi::SystemPorts::new(0x31, 0);
    for (steps, regs, dispatch_budget) in [
        (75, at_checksum, STEP_BUDGET),
        (checksum_steps, past_checksum, BIOS_CHECKSUM_DISPATCH_BUDGET),
    ] {
        let mut core = initial_core(initial, true);
        core[STEP_COUNT] = steps;
        let mut writes = Vec::new();
        switches = ppi::SystemPorts::new(0x31, 0);
        let mut machine = execute_device_io(
            program,
            core,
            &initial.ram,
            dispatch_budget,
            |access, clock| match access {
                DeviceAccess::Write(event) => {
                    if matches!(event.port, 0x61 | 0x63) {
                        switches.write(event.port, event.value, clock)?;
                    }
                    writes.push(event);
                    Ok(DeviceReply::Complete)
                }
                DeviceAccess::Read(port) => {
                    Err(format!("unexpected checksum port read {port:04X}").into())
                }
                access => Err(format!("unexpected checksum device request {access:?}").into()),
            },
        )?;
        assert_eq!(writes, expected_writes);
        let tape = &machine.snapshot();
        assert_eq!(tape[STEP_COUNT], 0);
        assert_eq!(
            outcome(tape)?,
            Outcome {
                regs,
                queue: vec![],
                status: 1
            },
            "after {steps} ROM instructions"
        );
        tape.memory.verify(&initial.ram);
        verify_unseeded_ram(tape, &initial.ram);
        final_core.copy_from_slice(&tape[..CORE_CELLS]);
        if steps == 75 {
            println!("PASS: original 5150 ROM delivered six OUT writes and reached F000:E20B in 75 instructions");
        }
    }
    println!("PASS: original 5150 ROM checksummed all 8192 bytes, returned through ROM, and reached F000:E0DA in {checksum_steps} instructions");
    Ok((final_core, switches))
}

fn check_port_input(
    run_plain: impl Fn(Core, &Ram) -> Result<TestState>,
    program: &Program,
) -> Result<()> {
    let initial = Snapshot {
        regs: Registers {
            ax: 0xA542,
            dx: 0xBABE,
            flags: 0xFAD7,
            ..Registers::default()
        },
        ram: vec![(0, 0xE4), (1, 0x41), (2, 0xEC), (3, 0xE6), (4, 0x21)],
        queue: vec![],
    };
    let mut core = initial_core(&initial, false);
    core[STEP_COUNT] = 3;
    let tape = run_plain(core, &initial.ram)?;
    assert_eq!(
        outcome(&tape)?,
        Outcome {
            regs: Registers {
                ip: 2,
                ..initial.regs
            },
            queue: vec![],
            status: 4,
        }
    );
    assert_eq!(port_write(|index| tape[index])?.port, 0x0041);
    assert_eq!(tape[CPU_CLOCK], 10);

    let mut reads = Vec::new();
    let mut writes = Vec::new();
    let mut machine = execute_device_io(
        program,
        core,
        &initial.ram,
        STEP_BUDGET,
        |access, clock| match access {
            DeviceAccess::Read(port) => {
                reads.push((port, clock));
                Ok(DeviceReply::Input(if port == 0x0041 { 0xFF } else { 0x12 }))
            }
            DeviceAccess::Write(event) => {
                writes.push((event, clock));
                Ok(DeviceReply::Complete)
            }
            access => Err(format!("unexpected I/O test device request {access:?}").into()),
        },
    )?;
    assert_eq!(reads, [(0x0041, 10), (0xBABE, 18)]);
    assert_eq!(
        writes,
        [(
            PortWrite {
                port: 0x21,
                value: 0x12
            },
            28
        )]
    );
    let tape = &machine.snapshot();
    assert_eq!(
        outcome(tape)?,
        Outcome {
            regs: Registers {
                ax: 0xA512,
                ip: 5,
                ..initial.regs
            },
            queue: vec![],
            status: 1,
        }
    );
    tape.memory.verify(&initial.ram);
    verify_unseeded_ram(tape, &initial.ram);
    Ok(())
}

fn check_pit_latch() -> Result<()> {
    let mut timer = pit::Channel1::default();
    timer.control(0x54)?;
    timer.write_low(0)?;
    timer.advance(1);
    assert_eq!(timer.read_low()?, 0);
    timer.advance(1);
    timer.control(0x40)?;
    timer.advance(9);
    timer.control(0x40)?;
    assert_eq!(
        timer.read_low()?,
        0xFF,
        "a second latch must preserve unread data"
    );
    assert_eq!(timer.read_low()?, 0xF6);
    timer.write_low(0x12)?;
    timer.advance(65_525);
    assert_eq!(
        timer.read_low()?,
        1,
        "mode 2 keeps the old period until reload"
    );
    timer.advance(1);
    assert_eq!(timer.read_low()?, 0x12);
    Ok(())
}

#[derive(Clone, serde::Serialize, Deserialize)]
struct TimerClock {
    refresh: pit::Channel1,
    system: pit::Channel0,
    previous_clock: u32,
    phase: u32,
}

impl TimerClock {
    fn new(clock: u32) -> Self {
        Self {
            refresh: pit::Channel1::default(),
            system: pit::Channel0::default(),
            previous_clock: clock,
            phase: clock % 4,
        }
    }

    fn advance(&mut self, clock: u32) -> u32 {
        // The PIT input is one quarter of the CPU clock, including the
        // fractional tick between requests and the 32-bit clock wrap.
        let elapsed = u64::from(clock.wrapping_sub(self.previous_clock)) + u64::from(self.phase);
        self.previous_clock = clock;
        let ticks = (elapsed / 4) as u32;
        self.refresh.advance(ticks);
        self.system.advance(ticks);
        self.phase = (elapsed % 4) as u32;
        ticks
    }

    fn drive_irq0(&mut self, controller: &mut pic::Controller) {
        if self.system.take_rising() {
            controller.set_irq(0, false);
            controller.set_irq(0, true);
        }
        controller.set_irq(0, self.system.output());
    }
}

fn check_dma_registers() -> Result<()> {
    let mut dma = dma::Controller::default();
    dma.write(0x00, 0x34)?;
    dma.write(0x02, 0x12)?;
    // The second access selects high byte even on another channel.
    assert_eq!(dma.read(0x00)?, 0x34);
    assert_eq!(dma.read(0x02)?, 0x12);
    dma.write(0x01, 0xAB)?;
    dma.write(0x0B, 0x58)?;
    dma.write(0x01, 0xCD)?;
    assert_eq!(
        dma.channels()[0].count,
        dma::Register {
            base: 0xCDAB,
            current: 0xCDAB
        }
    );
    assert_eq!(
        dma.channels()[1].address,
        dma::Register {
            base: 0x1200,
            current: 0x1200
        }
    );

    dma.write(0x08, 0x04)?;
    dma.write(0x0A, 0x02)?;
    assert_eq!(dma.command(), 0x04);
    assert_eq!(dma.mask(), 0x0B);
    dma.write(0x0A, 0x06)?;
    assert_eq!(dma.mask(), 0x0F);
    dma.write(0x0A, 0x00)?;
    assert_eq!(dma.read(0x01)?, 0xAB);
    assert_eq!(dma.read(0x01)?, 0xCD);
    assert_eq!(dma.read(0x01)?, 0xAB);
    dma.write(0x0C, 0)?;
    assert_eq!(dma.read(0x01)?, 0xAB);
    dma.write(0x0D, 0x12)?;
    assert_eq!(dma.command(), 0);
    assert_eq!(dma.mask(), 0x0F);
    assert_eq!(
        dma.read(0x01)?,
        0xAB,
        "master clear resets the pointer and keeps the count"
    );
    assert_eq!(dma.read(0x01)?, 0xCD);
    Ok(())
}

fn check_dma_instructions(run: impl Fn(&Snapshot, bool) -> Result<Outcome>) -> Result<()> {
    for (bx, ax, flags) in [(0x8000, 1, 0xFA16), (0, 1, 0xF297)] {
        let test = Snapshot {
            regs: Registers {
                bx,
                ax,
                flags: 0xF202,
                ..Registers::default()
            },
            ram: vec![],
            queue: vec![0x3B, 0xD8],
        };
        assert_eq!(
            run(&test, false)?,
            Outcome {
                regs: Registers {
                    flags,
                    ip: 2,
                    ..test.regs
                },
                queue: vec![],
                status: 1,
            }
        );
    }
    let invert = Snapshot {
        regs: Registers {
            ax: 0xA5FF,
            flags: 0xF293,
            ..Registers::default()
        },
        ram: vec![],
        queue: vec![0xF6, 0xD0],
    };
    assert_eq!(
        run(&invert, false)?,
        Outcome {
            regs: Registers {
                ax: 0xA500,
                ip: 2,
                ..invert.regs
            },
            queue: vec![],
            status: 1,
        }
    );
    let increment = Snapshot {
        regs: Registers {
            dx: 0xFFFF,
            flags: 0xF203,
            ..Registers::default()
        },
        ram: vec![],
        queue: vec![0x42],
    };
    assert_eq!(
        run(&increment, false)?,
        Outcome {
            regs: Registers {
                dx: 0,
                flags: 0xF257,
                ip: 1,
                ..increment.regs
            },
            queue: vec![],
            status: 1,
        }
    );
    Ok(())
}

fn check_bios_dma(
    program: &Program,
    machine: &mut TestMachine,
    ram: &Ram,
    timer: &mut TimerClock,
    dma: &mut dma::Controller,
) -> Result<Core> {
    let pending = port_write(|index| machine.read_cell(index))?;
    assert_eq!(
        pending,
        PortWrite {
            port: 0x0D,
            value: 0x12
        }
    );
    dma.write(pending.port, pending.value)?;
    machine.memory.bus.answer(&[0, 0]);

    // After master clear: five setup instructions, eight ten-instruction
    // register checks, NOT and JZ, then fourteen configuration instructions.
    const DMA_INSTRUCTIONS: u16 = 5 + 8 * 10 + 2 + 14;
    machine.write_cell(STEP_COUNT, DMA_INSTRUCTIONS);
    let mut writes = Vec::new();
    let mut reads = Vec::new();
    resume_device_io(program, machine, STEP_BUDGET, |access, clock| {
        timer.advance(clock);
        match access {
            DeviceAccess::Write(event) => {
                dma.write(event.port, event.value)?;
                writes.push((event.port, event.value));
                Ok(DeviceReply::Complete)
            }
            DeviceAccess::Read(port) => {
                let value = dma.read(port)?;
                reads.push((port, value));
                Ok(DeviceReply::Input(value))
            }
            access => Err(format!("unexpected DMA-test device request {access:?}").into()),
        }
    })?;
    let register_bytes: Vec<_> = (0..8).flat_map(|port| [(port, 0xFF); 2]).collect();
    assert_eq!(reads, register_bytes);
    let mut expected_writes = register_bytes;
    expected_writes.extend([
        (0x01, 0xFF),
        (0x01, 0xFF),
        (0x0B, 0x58),
        (0x08, 0),
        (0x0A, 0),
        (0x0B, 0x41),
        (0x0B, 0x42),
        (0x0B, 0x43),
    ]);
    assert_eq!(writes, expected_writes);
    assert_eq!(dma.command(), 0);
    assert_eq!(dma.mask(), 0x0E);
    for (channel, mode) in dma.channels().iter().zip([0x58, 0x40, 0x40, 0x40]) {
        assert_eq!(
            channel.address,
            dma::Register {
                base: 0xFFFF,
                current: 0xFFFF
            }
        );
        assert_eq!(
            channel.count,
            dma::Register {
                base: 0xFFFF,
                current: 0xFFFF
            }
        );
        assert_eq!(channel.mode, mode);
    }
    let tape = &machine.snapshot();
    assert_eq!(tape[STEP_COUNT], 0);
    assert_eq!(
        outcome(tape)?,
        Outcome {
            regs: Registers {
                ax: 0xFF43,
                bx: 0xFFFF,
                cx: 0,
                dx: 8,
                cs: 0xF000,
                ss: 0xF000,
                sp: 0xE018,
                ip: 0xE158,
                flags: 0xF002,
                ..Registers::default()
            },
            queue: vec![],
            status: 1,
        }
    );
    tape.memory.verify(ram);
    verify_unseeded_ram(tape, ram);
    println!("PASS: BIOS verified eight DMA registers, enabled channel 0 for refresh, and reached F000:E158");
    Ok(tape[..CORE_CELLS].try_into()?)
}

fn check_bios_timer(
    program: &Program,
    mut core: Core,
    ram: &Ram,
    switches: &mut ppi::SystemPorts,
) -> Result<()> {
    // Resume at the already-verified checksum exit. Timer 1 has not yet been
    // programmed, and the initial port writes did not touch it.
    // A latched low bit can repeat until the old 65536-tick period ends.
    // Allow the programmed FFh count to reload before testing the AND result.
    core[STEP_COUNT] = u16::MAX;
    let mut timer = TimerClock::new(cpu_clock(|index| core[index]));
    let mut dma = dma::Controller::default();
    let mut counts_written = Vec::new();
    let mut samples = [Vec::new(), Vec::new()];
    let mut machine = execute_device_io(program, core, ram, 600_000_000, |access, new_clock| {
        timer.advance(new_clock);
        match access {
            DeviceAccess::Write(PortWrite {
                port: 0x08,
                value: 0x04,
            }) => {
                dma.write(0x08, 0x04)?;
                Ok(DeviceReply::Complete)
            }
            DeviceAccess::Write(PortWrite { port: 0x43, value }) => {
                assert_eq!(dma.command() & 4, 4);
                timer.refresh.control(value)?;
                Ok(DeviceReply::Complete)
            }
            DeviceAccess::Write(PortWrite { port: 0x41, value }) => {
                counts_written.push(value);
                timer.refresh.write_low(value)?;
                Ok(DeviceReply::Complete)
            }
            DeviceAccess::Read(0x41) if (1..=2).contains(&counts_written.len()) => {
                let value = timer.refresh.read_low()?;
                samples[counts_written.len() - 1].push(value);
                Ok(DeviceReply::Input(value))
            }
            // Observe the timer checkpoint before delivering DMA master clear.
            DeviceAccess::Write(PortWrite {
                port: 0x0D,
                value: 0x12,
            }) => Ok(DeviceReply::Stop),
            DeviceAccess::Write(event) => {
                Err(format!("unexpected timer-test port write {event:?}").into())
            }
            DeviceAccess::Read(port) => {
                Err(format!("unexpected timer-test port read {port:04X}").into())
            }
            access => Err(format!("unexpected timer-test device request {access:?}").into()),
        }
    })?;
    assert_eq!(counts_written, [0, 0xFF, 0x12]);
    assert!(samples[0].len() > 1 && samples[1].len() > 1);
    let and_count = samples[1].len() as u16;
    for (values, op, initial, target) in [
        (&samples[0], u8::bitor as fn(u8, u8) -> u8, 0, 0xFF),
        (&samples[1], u8::bitand as fn(u8, u8) -> u8, 0xFF, 0),
    ] {
        let (last, prior) = values.split_last().unwrap();
        let accumulated = prior.iter().copied().fold(initial, op);
        assert_ne!(accumulated, target);
        assert_eq!(op(accumulated, *last), target);
    }
    let tape = &machine.snapshot();
    assert_eq!(
        outcome(tape)?,
        Outcome {
            regs: Registers {
                ax: 0xF012,
                bx: 0,
                cx: 1u16.wrapping_sub(and_count),
                dx: 0x03B8,
                cs: 0xF000,
                ss: 0xF000,
                sp: 0xE018,
                ip: 0xE119,
                flags: 0xF046,
                ..Registers::default()
            },
            queue: vec![],
            status: 3,
        }
    );
    tape.memory.verify(ram);
    verify_unseeded_ram(tape, ram);
    println!("PASS: BIOS timer 1 OR/AND tests ({} and {} reads), refresh count 12h, DMA reset pending at F000:E119", samples[0].len(), samples[1].len());
    let checkpoint = check_bios_dma(program, &mut machine, ram, &mut timer, &mut dma)?;
    check_bios_ram_init(program, checkpoint, ram, &mut timer, switches)
}

fn check_switch_ports() -> Result<()> {
    let mut switches = ppi::SystemPorts::new(0x31, 0x1A);
    switches.write(0x63, 0x99, 0)?;
    switches.write(0x61, 0xFC, 0)?;
    assert_eq!(switches.read(0x60)?, 0x31);
    assert_eq!(switches.read(0x62)?, 0x0A);
    switches.write(0x61, 0xF8, 0)?;
    assert_eq!(switches.read(0x62)?, 1);
    switches.write(0x61, 0x78, 0)?;
    assert_eq!(
        switches.read(0x60)?,
        0,
        "port A switched to the cleared keyboard latch"
    );
    Ok(())
}

fn check_string_store(run: impl Fn(Core, &Ram) -> Result<TestState>) -> Result<()> {
    for (di, next, flags) in [(0xFFFF, 0, 0xF293), (0, 0xFFFF, 0xF693)] {
        let address = physical(2, di);
        let initial = Snapshot {
            regs: Registers {
                ax: 0xA531,
                cs: 1,
                ds: 3,
                es: 2,
                di,
                cx: 7,
                flags,
                ..Registers::default()
            },
            ram: vec![(address, 0x7E)],
            // A CS override must not change STOSB's ES destination.
            queue: vec![0x2E, 0xAA, 0xFA],
        };
        let mut core = initial_core(&initial, false);
        core[STEP_COUNT] = 1;
        let tape = run(core, &initial.ram)?;
        assert_eq!(
            outcome(&tape)?,
            Outcome {
                regs: Registers {
                    ip: 2,
                    di: next,
                    ..initial.regs
                },
                queue: vec![0xFA],
                status: 1,
            }
        );
        tape.memory.verify(&[(address, 0x31)]);
        verify_unseeded_ram(&tape, &[(address, 0x31)]);
    }
    Ok(())
}

fn check_instruction_clocks(run: impl Fn(Core, &Ram) -> Result<Core>) -> Result<()> {
    for (code, clocks) in [
        (&[0xB8, 1, 0][..], 4),
        (&[0xBB, 1, 0], 4),
        (&[0x40], 2),
        (&[0x46], 2),
        (&[0xFE, 0xCC], 3),
        (&[0xD0, 0xE4], 2),
        (&[0x9F], 2),
        (&[0xFA], 2),
        (&[0x89, 0xD8], 2),
        (&[0x8B, 0xD8], 2),
        (&[0x8E, 0xD8], 2),
        (&[0xA1, 0x10, 0], 14),
        (&[0xFF, 0xE0], 11),
        (&[0xE3, 0], 18),
    ] {
        let initial = Snapshot {
            regs: Registers::default(),
            queue: code.to_vec(),
            ram: vec![(0x20, 0)],
        };
        let core = run(initial_core(&initial, false), &initial.ram)?;
        assert_eq!(core[STATUS], 1);
        assert_eq!(cpu_clock(|i| core[i]), clocks, "opcode {code:02X?}");
    }
    Ok(())
}

fn check_clock_wrap(program: &Program) -> Result<()> {
    let initial = Snapshot {
        regs: Registers::default(),
        ram: vec![],
        queue: vec![0xE4, 0x60],
    };
    let mut core = initial_core(&initial, false);
    core[STEP_COUNT] = 1;
    // IN costs ten clocks. Exercise both sides of the carry boundary, the
    // exact zero result and a carry out of the full 32-bit clock.
    for start in [0u32, 0x1234_FFF5, 0x1234_FFF6, 0x1234_FFFF, 0xFFFF_FFFC] {
        core[CPU_CLOCK] = start as u16;
        core[CPU_CLOCK_HIGH] = (start >> 16) as u16;
        let mut machine =
            execute_device_io(program, core, &initial.ram, STEP_BUDGET, |access, clock| {
                assert!(matches!(access, DeviceAccess::Read(0x60)));
                assert_eq!(clock, start.wrapping_add(10));
                Ok(DeviceReply::Input(0x31))
            })?;
        assert_eq!(outcome(machine.tape())?.regs.ax, 0x0031);
    }
    Ok(())
}

fn check_bios_ram_init(
    program: &Program,
    mut core: Core,
    ram: &Ram,
    timer: &mut TimerClock,
    switches: &mut ppi::SystemPorts,
) -> Result<()> {
    // Fifteen instructions prepare CX and AL, two per RAM byte, then
    // the expansion switch read, mask and taken branch to PIC setup.
    const CLEAR_INSTRUCTIONS: u16 = 15 + 2 * ONBOARD_RAM as u16 + 3;
    core[STEP_COUNT] = CLEAR_INSTRUCTIONS;
    let mut reads = Vec::new();
    let mut machine = execute_device_io(
        program,
        core,
        ram,
        RAM_CLEAR_DISPATCH_BUDGET,
        |access, clock| {
            timer.advance(clock);
            match access {
                DeviceAccess::Read(port) => {
                    let value = switches.read(port)?;
                    reads.push((port, value, clock));
                    Ok(DeviceReply::Input(value))
                }
                DeviceAccess::Write(event) => {
                    Err(format!("unexpected RAM-init port write {event:?}").into())
                }
                access => Err(format!("unexpected RAM-init device request {access:?}").into()),
            }
        },
    )?;
    assert_eq!(reads.len(), 2);
    assert_eq!((reads[0].0, reads[0].1), (0x60, 0x31));
    assert_eq!((reads[1].0, reads[1].1), (0x62, 0));
    assert!(reads[1].2.wrapping_sub(reads[0].2) > u32::from(u16::MAX));

    let tape = &machine.snapshot();
    assert_eq!(tape[STEP_COUNT], 0);
    assert_eq!(
        outcome(tape)?,
        Outcome {
            regs: Registers {
                bx: 0xDEAD,
                dx: 8,
                di: 0x4000,
                cs: 0xF000,
                ss: 0xF000,
                sp: 0xE018,
                ip: 0xE199,
                flags: 0xF046,
                ..Registers::default()
            },
            queue: vec![],
            status: 1,
        }
    );
    let mut expected: Vec<_> = ram
        .iter()
        .map(|&(address, byte)| (address, if address < ONBOARD_RAM { 0 } else { byte }))
        .collect();
    tape.memory.verify(&expected);
    verify_unseeded_ram(tape, &expected);
    println!("PASS: original BIOS read both switch banks, cleared all 16384 onboard RAM bytes, and reached F000:E199");
    check_bios_pic(program, tape, &mut expected, timer, switches)
}

fn check_pic_registers() -> Result<()> {
    let mut controller = pic::Controller::default();
    assert!(controller.read(0x21).is_err());
    for _ in 0..2 {
        controller.write(0x20, 0x13)?;
        controller.write(0x21, 0x0F)?;
        assert_eq!(controller.vector_base(), None);
        assert!(controller.write(0x21, 0x08).is_err());
        controller.write(0x21, 0x09)?;
        assert_eq!(controller.vector_base(), Some(8));
        assert_eq!(controller.read(0x21)?, 0);
        controller.write(0x21, 0xFF)?;
        assert_eq!(controller.read(0x21)?, 0xFF);
    }
    controller.set_irq(1, true);
    assert!(!controller.intr());
    controller.write(0x21, 0xFD)?;
    assert!(controller.intr());
    controller.acknowledge_first()?;
    assert_eq!(controller.in_service(), 2);
    assert!(!controller.intr());
    assert_eq!(controller.acknowledge_vector()?, 0x09);
    controller.set_irq(1, true);
    controller.write(0x20, 0x20)?;
    assert!(!controller.intr(), "a held line must not retrigger");
    controller.set_irq(1, false);
    controller.set_irq(1, true);
    assert!(controller.intr());
    Ok(())
}

fn check_bios_pic(
    program: &Program,
    checkpoint: &TestState,
    expected_ram: &mut Ram,
    timer: &mut TimerClock,
    switches: &mut ppi::SystemPorts,
) -> Result<()> {
    // Setup, then the ROM's keyboard reset delay and final port writes.
    const RESET_DELAY: u16 = 0x2956;
    const PIC_INSTRUCTIONS: u16 = 26 + RESET_DELAY + 6;
    let mut machine = TestMachine::restore(checkpoint)?;
    machine.write_cell(STEP_COUNT, PIC_INSTRUCTIONS);
    let mut controller = pic::Controller::default();
    let mut writes = Vec::new();
    resume_device_io(program, &mut machine, 600_000_000, |access, clock| {
        timer.advance(clock);
        match access {
            DeviceAccess::Write(PortWrite { port, value }) => {
                match port {
                    0x20 | 0x21 => controller.write(port, value)?,
                    0x61 => switches.write(port, value, clock)?,
                    _ => return Err(format!("unexpected PIC-setup port write {port:04X}").into()),
                }
                writes.push((port, value, clock));
                Ok(DeviceReply::Complete)
            }
            DeviceAccess::Read(port) => {
                Err(format!("unexpected PIC-setup port read {port:04X}").into())
            }
            access => Err(format!("unexpected PIC-setup device request {access:?}").into()),
        }
    })?;
    let ports: Vec<_> = writes
        .iter()
        .map(|&(port, value, _)| (port, value))
        .collect();
    assert_eq!(
        ports,
        [
            (0x20, 0x13),
            (0x21, 0x08),
            (0x21, 0x09),
            (0x61, 0x0C),
            (0x61, 0xCC),
            (0x61, 0x4C),
            (0x21, 0xFD)
        ]
    );
    // MOV CX,imm and MOV AL,imm each cost four clocks, OUT costs ten.
    // LOOP costs 17 clocks when taken and five clocks on the last iteration.
    let keyboard_delay = 4 + 17 * (u32::from(RESET_DELAY) - 1) + 5 + 4 + 10;
    assert_eq!(writes[4].2.wrapping_sub(writes[3].2), keyboard_delay);
    assert_eq!(controller.vector_base(), Some(8));
    assert_eq!(controller.read(0x21)?, 0xFD);

    let tape = &machine.snapshot();
    assert_eq!(tape[STEP_COUNT], 0);
    assert_eq!(
        outcome(tape)?,
        Outcome {
            regs: Registers {
                ax: 0x00FD,
                bx: 0x0026,
                dx: 8,
                si: 0x0040,
                cs: 0xF000,
                sp: 0x3FEE,
                ip: 0xE69D,
                flags: 0xF002,
                ..Registers::default()
            },
            queue: vec![],
            status: 1,
        }
    );
    // IRQ1 vector, preserved BDA reset word, and the near-CALL return address.
    for (address, word) in [
        (0x24, 0xE2B6u16),
        (0x26, 0xF000),
        (0x472, 0xDEAD),
        (0x3FEE, 0xE1D1),
    ] {
        let [low, high] = word.to_le_bytes();
        expected_ram[address].1 = low;
        expected_ram[address + 1].1 = high;
    }
    tape.memory.verify(expected_ram);
    verify_unseeded_ram(tape, expected_ram);
    println!("PASS: original BIOS initialized the 8259A, installed vector 09h, drove the keyboard reset lines, and unmasked IRQ1 at F000:E69D");
    check_bios_keyboard(
        program,
        tape,
        expected_ram,
        timer,
        switches,
        &mut controller,
    )
}

fn check_interrupt_boundary(program: &Program) -> Result<()> {
    let initial = Snapshot {
        regs: Registers {
            ip: 0x0100,
            sp: 0x0200,
            flags: 0xF003,
            ..Registers::default()
        },
        // STI, MOV SS,AX, then the first byte of MOV AH,0.
        queue: vec![0xFB, 0x8E, 0xD0, 0xB4],
        ram: vec![
            (0x24, 0x40),
            (0x25, 0x01),
            (0x104, 0),
            (0x105, 0xB4),
            (0x106, 0xA5),
            (0x107, 0xFA),
            (0x140, 0xF8),
            (0x141, 0xCF),
            (0x200, 0x7B),
        ],
    };
    let mut core = initial_core(&initial, false);
    core[IRQ_POLL] = 1;
    core[STEP_COUNT] = 7;
    let mut events = Vec::new();
    let mut first_ack = false;
    let mut machine =
        execute_device_io(program, core, &initial.ram, STEP_BUDGET, |access, clock| {
            let reply = match access {
                DeviceAccess::SampleIntr => DeviceReply::Input(u8::from(!first_ack)),
                DeviceAccess::AcknowledgeFirst => {
                    first_ack = true;
                    DeviceReply::Complete
                }
                DeviceAccess::AcknowledgeVector => DeviceReply::Input(9),
                access => {
                    return Err(format!("unexpected interrupt test request {access:?}").into())
                }
            };
            events.push((access, clock));
            Ok(reply)
        })?;
    assert_eq!(
        events,
        [
            (DeviceAccess::SampleIntr, 8),
            (DeviceAccess::AcknowledgeFirst, 8),
            (DeviceAccess::AcknowledgeVector, 12),
            (DeviceAccess::SampleIntr, 131),
        ]
    );
    let tape = &machine.snapshot();
    assert_eq!(
        outcome(tape)?,
        Outcome {
            regs: Registers {
                ax: 0xA500,
                ip: 0x0108,
                ..initial.regs
            },
            queue: vec![],
            status: 1,
        }
    );
    let mut expected = initial.ram;
    expected.extend([
        (0x1FA, 5),
        (0x1FB, 1),
        (0x1FC, 0),
        (0x1FD, 0),
        (0x1FE, 3),
        (0x1FF, 0xF2),
    ]);
    tape.memory.verify(&expected);
    verify_unseeded_ram(tape, &expected);
    Ok(())
}

fn check_bios_keyboard(
    program: &Program,
    checkpoint: &TestState,
    expected_ram: &mut Ram,
    timer: &mut TimerClock,
    switches: &mut ppi::SystemPorts,
    controller: &mut pic::Controller,
) -> Result<()> {
    let mut machine = TestMachine::restore(checkpoint)?;
    machine.write_cell(IRQ_POLL, 1);
    machine.write_cell(STEP_COUNT, 40_000);
    let mut trace = Vec::new();
    resume_device_io(program, &mut machine, 600_000_000, |access, clock| {
        timer.advance(clock);
        switches.advance(clock);
        controller.set_irq(1, switches.keyboard_irq());
        let value = match access {
            DeviceAccess::BusGrant => return Err("unexpected DMA grant in keyboard test".into()),
            DeviceAccess::SampleIntr => return Ok(DeviceReply::Input(u8::from(controller.intr()))),
            DeviceAccess::AcknowledgeFirst => {
                controller.acknowledge_first()?;
                assert_eq!(controller.in_service(), 2);
                trace.push((access, 0));
                return Ok(DeviceReply::Complete);
            }
            DeviceAccess::AcknowledgeVector => controller.acknowledge_vector()?,
            DeviceAccess::Read(port) => switches.read(port)?,
            DeviceAccess::Write(PortWrite { port, value }) => {
                match port {
                    0x20 | 0x21 => controller.write(port, value)?,
                    0x61 => {
                        switches.write(port, value, clock)?;
                        controller.set_irq(1, switches.keyboard_irq());
                    }
                    _ => {
                        return Err(format!("unexpected keyboard-test port write {port:04X}").into())
                    }
                }
                trace.push((access, 0));
                // The BIOS has read the byte and cleared the latch. Finish
                // the already-delivered OUT and execute its near RET next.
                return Ok(if port == 0x61 && value == 0xCC {
                    DeviceReply::Stop
                } else {
                    DeviceReply::Complete
                });
            }
        };
        trace.push((access, value));
        Ok(DeviceReply::Input(value))
    })?;
    assert_eq!(
        trace,
        [
            (DeviceAccess::AcknowledgeFirst, 0),
            (DeviceAccess::AcknowledgeVector, 9),
            (
                DeviceAccess::Write(PortWrite {
                    port: 0x21,
                    value: 0xFF
                }),
                0
            ),
            (
                DeviceAccess::Write(PortWrite {
                    port: 0x20,
                    value: 0x20
                }),
                0
            ),
            (DeviceAccess::Read(0x60), 0xAA),
            (
                DeviceAccess::Write(PortWrite {
                    port: 0x61,
                    value: 0xCC
                }),
                0
            ),
        ]
    );
    machine.memory.bus.answer(&[0, 0]); // Complete the pending port 61h write.
    let before_return = outcome(machine.tape())?;
    assert_eq!((before_return.regs.ip, before_return.status), (0xE6B1, 3));
    assert_eq!(controller.read(0x21)?, 0xFF);
    assert_eq!(controller.in_service(), 0);
    assert!(!switches.keyboard_irq());

    machine.write_cell(STEP_COUNT, 1);
    resume_device_io(program, &mut machine, STEP_BUDGET, |access, clock| {
        timer.advance(clock);
        assert_eq!(access, DeviceAccess::SampleIntr);
        assert!(!controller.intr());
        Ok(DeviceReply::Input(0))
    })?;
    let tape = &machine.snapshot();
    let returned = outcome(tape)?;
    assert_eq!(
        returned,
        Outcome {
            regs: Registers {
                ax: 0x01CC,
                bx: 0x00AA,
                cx: before_return.regs.cx,
                dx: 8,
                si: 0x0040,
                cs: 0xF000,
                sp: 0x3FF0,
                ip: 0xE1D1,
                flags: 0xF202,
                ..Registers::default()
            },
            queue: vec![],
            status: 1,
        }
    );
    assert_ne!(returned.regs.cx, 0, "the wait loop timed out");

    // The handler saved AX above the interrupt frame. The IRQ interrupted one
    // of the three polling instructions while the earlier TEST showed AH=0.
    let interrupted_ip =
        u16::from(tape.memory.read(0x3FE8)) | (u16::from(tape.memory.read(0x3FE9)) << 8);
    assert!(matches!(interrupted_ip, 0xE6A2 | 0xE6A5 | 0xE6A7));
    for (address, word) in [
        (0x3FE6, 0x01FDu16),
        (0x3FE8, interrupted_ip),
        (0x3FEA, 0xF000),
        (0x3FEC, 0xF246),
    ] {
        let [low, high] = word.to_le_bytes();
        expected_ram[address].1 = low;
        expected_ram[address + 1].1 = high;
    }
    tape.memory.verify(expected_ram);
    verify_unseeded_ram(tape, expected_ram);
    println!("PASS: original BIOS handled keyboard IRQ1 through vector 09h, read AAh, and returned to F000:E1D1");
    check_bios_ram_patterns(program, tape, expected_ram, timer, switches, controller)
}

fn check_repeat_store(run: impl Fn(Core, &Ram) -> Result<TestState>) -> Result<()> {
    for (cx, flags, di, next_di, expected) in [
        (0, 0xF8D7, 1, 1, [(0, 0x12), (1, 0x34)]),
        (2, 0xFCD7, 1, 0xFFFF, [(0, 0xA5), (1, 0xA5)]),
        (2, 0xF8D7, 0, 2, [(0, 0xA5), (1, 0xA5)]),
    ] {
        let initial = Snapshot {
            regs: Registers {
                ax: 0x5AA5,
                cx,
                di,
                ds: 1,
                flags,
                ..Registers::default()
            },
            ram: vec![(0, 0x12), (1, 0x34), (0x10, 0x7B)],
            queue: vec![0xF3, 0xAA, 0xF8],
        };
        let mut core = initial_core(&initial, false);
        core[STEP_COUNT] = 1;
        let tape = run(core, &initial.ram)?;
        assert_eq!(
            outcome(&tape)?,
            Outcome {
                regs: Registers {
                    cx: 0,
                    di: next_di,
                    ip: 2,
                    ..initial.regs
                },
                queue: vec![0xF8],
                status: 1,
            }
        );
        let expected = [expected[0], expected[1], (0x10, 0x7B)];
        tape.memory.verify(&expected);
        verify_unseeded_ram(&tape, &expected);
    }
    Ok(())
}

fn check_physical_boundaries(run: impl Fn(Core, &Ram) -> Result<TestState>) -> Result<()> {
    for address in [0x03FFFu32, 0xFBFFF, 0xFFFFF] {
        let initial = Snapshot {
            regs: Registers {
                ds: (address >> 4) as u16,
                si: 0x0F,
                flags: 0xF203,
                ..Registers::default()
            },
            ram: vec![(address, 0x13), ((address + 1) & 0xF_FFFF, 0x34)],
            // LODSB; MOV AH,AL; LODSB
            queue: vec![0xAC, 0x8A, 0xE0, 0xAC],
        };
        let mut core = initial_core(&initial, false);
        core[STEP_COUNT] = 3;
        let tape = run(core, &initial.ram)?;
        assert_eq!(
            outcome(&tape)?,
            Outcome {
                regs: Registers {
                    ax: 0x1334,
                    ip: 4,
                    si: 0x11,
                    ..initial.regs
                },
                queue: vec![],
                status: 1,
            },
            "reading consecutive physical addresses at {address:05X}"
        );
        tape.memory.verify(&initial.ram);
        verify_unseeded_ram(&tape, &initial.ram);
    }
    Ok(())
}

fn check_interruptible_store(program: &Program, bytes: &[u8]) -> Result<()> {
    let mut initial = Snapshot {
        regs: Registers {
            ax: 0x00A5,
            cx: 3,
            di: 0x0200,
            ip: 0x0100,
            sp: 0x0300,
            flags: 0xF203,
            ..Registers::default()
        },
        ram: vec![(0x24, 0x40), (0x25, 1), (0x140, 0xCF), (0x300, 0x7B)],
        queue: vec![],
    };
    initial.ram.extend(
        bytes
            .iter()
            .enumerate()
            .map(|(offset, &byte)| (0x100 + offset as u32, byte)),
    );
    let mut core = initial_core(&initial, false);
    core[STEP_COUNT] = 3;
    core[IRQ_POLL] = 1;
    let mut vectors = 0;
    let mut machine = execute_device_io(
        program,
        core,
        &initial.ram,
        STEP_BUDGET,
        |access, clock| match access {
            DeviceAccess::SampleIntr => {
                Ok(DeviceReply::Input(u8::from(vectors == 0 && clock != 0)))
            }
            DeviceAccess::AcknowledgeFirst => {
                assert_eq!(clock, 19, "interrupt after the first store");
                Ok(DeviceReply::Complete)
            }
            DeviceAccess::AcknowledgeVector => {
                vectors += 1;
                Ok(DeviceReply::Input(9))
            }
            _ => Err(format!("unexpected repeated-store device request {access:?}").into()),
        },
    )?;
    assert_eq!(vectors, 1);
    // Original silicon saves the IP of the last prefix. When ES follows REP,
    // IRET resumes a single STOSB. CX still counts the outstanding repeats.
    let resumed_repeat = bytes[bytes.len() - 2] == 0xf3;
    let tape = &machine.snapshot();
    assert_eq!(
        outcome(tape)?,
        Outcome {
            regs: Registers {
                cx: if resumed_repeat { 0 } else { 2 },
                di: if resumed_repeat { 0x0203 } else { 0x0202 },
                ip: 0x0100 + bytes.len() as u16,
                ..initial.regs
            },
            queue: vec![],
            status: 1,
        }
    );
    let mut expected = initial.ram;
    expected.extend([
        (0x200, 0xA5),
        (0x201, 0xA5),
        (0x202, if resumed_repeat { 0xA5 } else { 0 }),
        (0x2FA, (bytes.len() - 2) as u8),
        (0x2FB, 1),
        (0x2FC, 0),
        (0x2FD, 0),
        (0x2FE, 3),
        (0x2FF, 0xF2),
    ]);
    tape.memory.verify(&expected);
    verify_unseeded_ram(tape, &expected);
    Ok(())
}

/// Time the ROM's first backward pass from the end of its FF fill to the
/// fall-through of LOOP. Parsing, tape setup and verification are outside it.
fn bench_ram_pass(program: &Program, bios: &[u8]) -> Result<()> {
    let mut initial = cold_reset_snapshot(bios)?;
    let bank = ONBOARD_RAM as u16;
    initial.regs = Registers {
        cs: 0xF000,
        ip: 0xE030,
        ss: 0xF000,
        sp: 0xE01A,
        ax: 0xFFFF,
        dx: 0xAA55,
        bx: bank,
        cx: bank,
        si: bank - 1,
        di: bank - 1,
        flags: 0xF416,
        ..Registers::default()
    };
    initial.queue.clear();
    for (address, byte) in &mut initial.ram {
        if *address < ONBOARD_RAM {
            *byte = 0xFF;
        }
    }
    let mut core = initial_core(&initial, false);
    core[IRQ_POLL] = 1;
    core[STEP_COUNT] = u16::MAX;
    let (mut memory, mut machine) = Memory::initialize(core, &initial.ram)?;
    let start = std::time::Instant::now();
    for i in 1..=bank {
        let access = memory
            .run(&mut machine, STEP_BUDGET, |m, b| Ok(m.run(program, b)?))?
            .device()?
            .map(|(access, _)| access);
        if access != Some(DeviceAccess::Read(0x62)) {
            return Err(format!("expected parity read {i}, got {access:?}").into());
        }
        memory.bus.answer(&[0, 0]); // Inactive parity-error pins.
        if i == bank {
            // IN is already charged to STEP_COUNT. Run AND through LOOP.
            machine.write_cell(STEP_COUNT, 8);
        } else if machine.read_cell(STEP_COUNT) < 32 {
            machine.write_cell(STEP_COUNT, u16::MAX);
        }
    }
    assert_eq!(
        memory.run(&mut machine, STEP_BUDGET, |m, b| Ok(m.run(program, b)?))?,
        BusStop::Halted
    );
    let elapsed = start.elapsed();
    let dispatches = machine.dispatches();
    let result = outcome(machine.tape())?;
    assert_eq!(result.status, 1);
    assert_eq!((result.regs.cs, result.regs.ip), (0xF000, 0xE047));
    assert_eq!(
        (result.regs.cx, result.regs.si, result.regs.di),
        (0, u16::MAX, u16::MAX)
    );
    for (address, byte) in &mut initial.ram {
        if *address < ONBOARD_RAM {
            *byte = 0x55;
        }
    }
    memory.verify(&initial.ram);
    println!("16 KiB BIOS FF -> 55 pass in {:.3} s, {dispatches} BF dispatches, {} guest clocks, {bank} parity reads",
        elapsed.as_secs_f64(), cpu_clock(|i| machine.read_cell(i)));
    Ok(())
}

fn check_bios_ram_patterns(
    program: &Program,
    checkpoint: &TestState,
    expected_ram: &mut Ram,
    timer: &mut TimerClock,
    switches: &mut ppi::SystemPorts,
    controller: &mut pic::Controller,
) -> Result<()> {
    let mut machine = TestMachine::restore(checkpoint)?;
    machine.write_cell(STEP_COUNT, u16::MAX);
    // The REP fill after the manufacturing check runs before the first IN.
    let mut budget = RAM_CLEAR_DISPATCH_BUDGET;
    for (pattern, backwards) in [
        (0xFFu8, true),
        (0x55, false),
        (0xAA, true),
        (0x01, false),
        (0x00, true),
    ] {
        for offset in 0..ONBOARD_RAM {
            loop {
                let (access, clock) = next_device_access(program, &mut machine, budget)?
                    .ok_or("CPU halted before parity read")?;
                timer.advance(clock);
                match access {
                    DeviceAccess::SampleIntr => {
                        assert!(!controller.intr());
                        machine.memory.bus.answer(&[0, 0]);
                    }
                    DeviceAccess::Read(0x62) => {
                        budget = STEP_BUDGET;
                        break;
                    }
                    _ => return Err(format!("expected parity read for pattern {pattern:02X} after {offset} bytes, got {access:?}; CPU {:?}", outcome(machine.tape())?).into()),
                }
            }
            if offset == 0 || offset == ONBOARD_RAM - 1 {
                let tape = &machine.snapshot();
                let regs = outcome(tape)?.regs;
                let address = if backwards {
                    ONBOARD_RAM - 1 - offset
                } else {
                    offset
                } as u16;
                let next_si = if backwards {
                    address.wrapping_sub(1)
                } else {
                    address + 1
                };
                assert_eq!((regs.cs, regs.ip, regs.ds, regs.es), (0xF000, 0xE037, 0, 0));
                assert_eq!(regs.si, next_si, "pattern {pattern:02X}, byte {offset}");
                assert_eq!(regs.cx, (ONBOARD_RAM - offset) as u16);
                assert_eq!(regs.flags & 0x0400 != 0, backwards);
                assert_eq!(regs.ax, u16::from(pattern) << 8);
                assert_eq!(
                    u16::from(tape.memory.read(ONBOARD_RAM)),
                    u16::from(RAM_GUARD)
                );
                if offset == 0 {
                    // At the first parity read the previous pass has finished
                    // writing, and this pass has yet to store its first byte.
                    for address in 0..ONBOARD_RAM {
                        assert_eq!(
                            u16::from(tape.memory.read(address)),
                            u16::from(pattern),
                            "RAM at {address:04X}"
                        );
                    }
                }
            }
            // Refill the test runner's 16-bit instruction allowance while
            // paused at IN, keeping the CPU and motherboard RAM live.
            if machine.read_cell(STEP_COUNT) < 32 {
                machine.write_cell(STEP_COUNT, u16::MAX);
            }
            let parity = switches.read(0x62)?;
            assert_eq!(parity & 0xC0, 0);
            machine.memory.bus.answer(&[0, parity]);
        }
        println!("PASS: original BIOS read back RAM pattern {pattern:02X}h across all {ONBOARD_RAM} bytes");
    }

    // Finish the last zero comparison, RET through the ROM's dummy stack,
    // and take the success branch after the return.
    machine.write_cell(STEP_COUNT, 10);
    assert_eq!(
        next_device_access(program, &mut machine, STEP_BUDGET)?,
        None
    );
    let tape = &machine.snapshot();
    assert_eq!(
        outcome(tape)?,
        Outcome {
            regs: Registers {
                bx: 0x4000,
                dx: 1,
                si: 0xFFFF,
                di: 0x3FFF,
                cs: 0xF000,
                ss: 0xF000,
                sp: 0xE01A,
                ip: 0xE1F2,
                flags: 0xF446,
                ..Registers::default()
            },
            queue: vec![],
            status: 1,
        }
    );
    for (address, byte) in expected_ram.iter_mut() {
        if *address < ONBOARD_RAM {
            *byte = 0;
        }
    }
    tape.memory.verify(expected_ram);
    verify_unseeded_ram(tape, expected_ram);
    println!("PASS: original BIOS completed the 16 KiB RAM pattern test and reached F000:E1F2");
    check_bios_pic_mask(program, tape, expected_ram, timer, controller, switches)
}

fn check_byte_rotates(run: impl Fn(&Snapshot, bool) -> Result<Outcome>) -> Result<()> {
    for (encoding, before, count, after, flags) in [
        (0xC0, 0x80, 0, 0x80, 0xF246),
        (0xC0, 0x80, 1, 1, 0xFA47),
        (0xC8, 1, 1, 0x80, 0xFA47),
    ] {
        let initial = Snapshot {
            regs: Registers {
                ax: 0xA500 | before,
                cx: count,
                flags: 0xF246,
                ..Registers::default()
            },
            queue: vec![0xD2, encoding],
            ram: vec![],
        };
        assert_eq!(
            run(&initial, false)?,
            Outcome {
                regs: Registers {
                    ax: 0xA500 | after,
                    ip: 2,
                    flags,
                    ..initial.regs
                },
                queue: vec![],
                status: 1,
            }
        );
    }
    Ok(())
}

fn check_signed_word_add(run: impl Fn(&Snapshot, bool) -> Result<Outcome>) -> Result<()> {
    for (bx, byte, result, flags) in [(0x7FFF, 1, 0x8000, 0xF896), (1, 0xFF, 0, 0xF057)] {
        let initial = Snapshot {
            regs: Registers {
                bx,
                flags: 0xF003,
                ..Registers::default()
            },
            ram: vec![],
            queue: vec![0x83, 0xC3, byte],
        };
        assert_eq!(
            run(&initial, false)?,
            Outcome {
                regs: Registers {
                    bx: result,
                    ip: 3,
                    flags,
                    ..initial.regs
                },
                queue: vec![],
                status: 1,
            }
        );
    }
    Ok(())
}

fn check_es_word_stores(run: impl Fn(Core, &Ram) -> Result<TestState>) -> Result<()> {
    let code = [0x26, 0xC7, 0x06, 0x10, 0, 0x34, 0x12, 0x2E, 0xAB];
    let mut ram: Vec<_> = code
        .into_iter()
        .enumerate()
        .map(|(offset, byte)| (0x100 + offset as u32, byte))
        .collect();
    ram.extend([(0x112, 0xA7), (0x210, 0xB8), (0x314, 0xC9)]);
    let initial = Snapshot {
        regs: Registers {
            ax: 0xA55A,
            di: 0x12,
            cs: 0x10,
            ds: 0x20,
            es: 0x30,
            flags: 0xF403,
            ..Registers::default()
        },
        ram,
        queue: vec![],
    };
    let mut core = initial_core(&initial, false);
    core[STEP_COUNT] = 2;
    let tape = run(core, &initial.ram)?;
    assert_eq!(
        outcome(&tape)?,
        Outcome {
            regs: Registers {
                di: 0x10,
                ip: 9,
                ..initial.regs
            },
            queue: vec![],
            status: 1,
        }
    );
    let mut expected = initial.ram;
    expected.extend([(0x310, 0x34), (0x311, 0x12), (0x312, 0x5A), (0x313, 0xA5)]);
    tape.memory.verify(&expected);
    verify_unseeded_ram(&tape, &expected);
    Ok(())
}

fn check_pit_terminal_count() -> Result<()> {
    let mut system = pit::Channel0::default();
    assert!(system.write_count(3).is_err());
    system.control(0x10)?;
    system.write_count(3)?;
    system.advance(3);
    assert!(!system.output());
    system.advance(1);
    assert!(system.output());
    system.advance(u32::MAX);
    assert!(system.output(), "mode 0 holds OUT high at terminal count");
    system.write_count(0)?;
    assert!(!system.output());
    system.advance(65_536);
    assert!(
        !system.output(),
        "binary zero means 65536 after the load tick"
    );
    system.advance(1);
    assert!(system.output());
    system.control(0x10)?;
    system.advance(100);
    assert!(!system.output(), "a mode write cancels the previous count");
    Ok(())
}

fn check_pit_square_wave() -> Result<()> {
    let mut channel = pit::Channel0::default();
    channel.control(0x36)?;
    assert!(channel.output());
    assert!(channel.take_rising());
    channel.write_count(5)?;
    channel.advance(100);
    assert!(channel.output());
    assert!(!channel.take_rising());
    channel.write_count(0)?;
    channel.advance(3);
    assert!(channel.output());
    channel.advance(1);
    assert!(!channel.output());
    channel.advance(2);
    assert!(channel.output());
    assert!(channel.take_rising());
    channel.advance(8);
    assert!(!channel.output());
    assert!(
        channel.take_rising(),
        "a complete period during a batched advance raises IRQ0"
    );
    Ok(())
}

fn expect_onboard_word(ram: &mut Ram, address: usize, value: u16) {
    let [low, high] = value.to_le_bytes();
    assert_eq!(ram[address].0, address as u32);
    assert_eq!(ram[address + 1].0, address as u32 + 1);
    ram[address].1 = low;
    ram[address + 1].1 = high;
}

fn check_bios_pic_mask(
    program: &Program,
    checkpoint: &TestState,
    expected_ram: &mut Ram,
    timer: &mut TimerClock,
    controller: &mut pic::Controller,
    switches: &mut ppi::SystemPorts,
) -> Result<()> {
    const LOOP_LENGTH: u32 = 65_536;
    const WAIT_INSTRUCTIONS: u32 = 2 * LOOP_LENGTH;
    let mut machine = TestMachine::restore(checkpoint)?;
    machine.write_cell(STEP_COUNT, u16::MAX);
    let mut mask_accesses = Vec::new();
    let mut samples = 0;
    while let Some((access, clock)) = next_device_access(program, &mut machine, STEP_BUDGET)? {
        timer.advance(clock);
        match access {
            DeviceAccess::Write(PortWrite { port: 0x21, value }) => {
                controller.write(0x21, value)?;
                mask_accesses.push((false, value));
                machine.memory.bus.answer(&[0, 0]);
            }
            DeviceAccess::Read(0x21) => {
                let value = controller.read(0x21)?;
                mask_accesses.push((true, value));
                machine.memory.bus.answer(&[0, value]);
            }
            DeviceAccess::SampleIntr => {
                assert!(!controller.intr());
                samples += 1;
                let expected = match samples {
                    1 => Some((0xE275, 0)),
                    LOOP_LENGTH => Some((0xE275, 1)),
                    n if n == LOOP_LENGTH + 1 => Some((0xE277, 0)),
                    WAIT_INSTRUCTIONS => Some((0xE277, 1)),
                    _ => None,
                };
                if let Some(expected) = expected {
                    let regs = outcome(machine.tape())?.regs;
                    assert_eq!((regs.ip, regs.cx), expected);
                }
                if samples == WAIT_INSTRUCTIONS {
                    // The current LOOP is already in progress. Leave two
                    // more instruction slots for OR and the success branch.
                    machine.write_cell(STEP_COUNT, 2);
                } else if samples < WAIT_INSTRUCTIONS && machine.read_cell(STEP_COUNT) < 32 {
                    machine.write_cell(STEP_COUNT, u16::MAX);
                }
                machine.memory.bus.answer(&[0, 0]);
            }
            _ => return Err(format!("unexpected PIC mask-test device request {access:?}").into()),
        }
    }
    assert_eq!(
        mask_accesses,
        [(false, 0), (true, 0), (false, 0xFF), (true, 0xFF)]
    );
    assert_eq!(samples, WAIT_INSTRUCTIONS + 2);
    assert_eq!(controller.read(0x21)?, 0xFF);

    let tape = &machine.snapshot();
    assert_eq!(
        outcome(tape)?,
        Outcome {
            regs: Registers {
                bx: 0x4020,
                dx: 1,
                si: 0xFFFF,
                di: 0x0040,
                cs: 0xF000,
                ss: 0x0030,
                sp: 0x0100,
                ip: 0xE285,
                flags: 0xF246,
                ..Registers::default()
            },
            queue: vec![],
            status: 1,
        }
    );
    // NMI, Print Screen and the eight temporary hardware IRQ vectors.
    for (address, offset) in [(0x08, 0xE2C3), (0x14, 0xFF54)]
        .into_iter()
        .chain((0x20..0x40).step_by(4).map(|address| (address, 0xE2B6)))
    {
        expect_onboard_word(expected_ram, address, offset);
        expect_onboard_word(expected_ram, address + 2, 0xF000);
    }
    tape.memory.verify(expected_ram);
    verify_unseeded_ram(tape, expected_ram);
    println!("PASS: BIOS read back PIC masks 00h and FFh and saw no IRQs during {WAIT_INSTRUCTIONS} LOOP instructions");
    check_bios_system_timer(program, tape, expected_ram, timer, controller, switches)
}

fn check_bios_system_timer(
    program: &Program,
    checkpoint: &TestState,
    expected_ram: &mut Ram,
    timer: &mut TimerClock,
    controller: &mut pic::Controller,
    switches: &mut ppi::SystemPorts,
) -> Result<()> {
    let mut machine = TestMachine::restore(checkpoint)?;
    machine.write_cell(STEP_COUNT, 512);
    let mut writes = Vec::new();
    let mut count_clocks = Vec::new();
    let mut ack_clocks = Vec::new();
    let mut vectors = Vec::new();
    while let Some((access, clock)) = next_device_access(program, &mut machine, STEP_BUDGET)? {
        timer.advance(clock);
        timer.drive_irq0(controller);
        match access {
            DeviceAccess::SampleIntr => {
                machine.memory.bus.answer(&[0, u8::from(controller.intr())])
            }
            DeviceAccess::AcknowledgeFirst => {
                controller.acknowledge_first()?;
                assert_eq!(controller.in_service(), 1);
                ack_clocks.push(clock);
                machine.memory.bus.answer(&[0, 0]);
            }
            DeviceAccess::AcknowledgeVector => {
                let vector = controller.acknowledge_vector()?;
                vectors.push(vector);
                machine.memory.bus.answer(&[0, vector]);
            }
            DeviceAccess::Write(PortWrite { port, value }) => {
                writes.push((port, value));
                machine.memory.bus.answer(&[0, 0]);
                match port {
                    0x20 | 0x21 => controller.write(port, value)?,
                    0x43 => timer.system.control(value)?,
                    0x40 => {
                        timer.system.write_count(value)?;
                        count_clocks.push(clock);
                    }
                    _ => return Err(format!("unexpected timer 0 port write {port:04X}").into()),
                }
                timer.drive_irq0(controller);
                if port == 0x21 && value == 0xFE && count_clocks.len() == 2 {
                    // After retiring this OUT, the slow check polls exactly
                    // 12h times with TEST/JNZ/LOOP before JMP TST8.
                    machine.write_cell(STEP_COUNT, 3 * 0x12 + 1);
                }
            }
            _ => return Err(format!("unexpected timer 0 device request {access:?}").into()),
        }
    }
    assert_eq!(
        writes,
        [
            (0x21, 0xFE),
            (0x43, 0x10),
            (0x40, 0x16),
            (0x21, 0xFF),
            (0x20, 0x20),
            (0x40, 0xFF),
            (0x21, 0xFE)
        ]
    );
    assert_eq!(vectors, [8]);
    assert_eq!(ack_clocks.len(), 1);
    let irq_delay = ack_clocks[0].wrapping_sub(count_clocks[0]);
    // 22 PIT ticks at four CPU clocks each, a load tick, and up to
    // one instruction boundary of latency in the polling loop.
    assert!((89..109).contains(&irq_delay));
    timer.advance(cpu_clock(|index| machine.read_cell(index)));
    assert!(!timer.system.output());
    assert!(!controller.intr());
    assert_eq!(controller.in_service(), 0);
    assert_eq!(controller.read(0x21)?, 0xFE);

    let tape = &machine.snapshot();
    assert_eq!(
        outcome(tape)?,
        Outcome {
            regs: Registers {
                ax: 0x00FE,
                bx: 0x4020,
                dx: 1,
                si: 0xFFFF,
                di: 0x0040,
                cs: 0xF000,
                ss: 0x0030,
                sp: 0x0100,
                ip: 0xE2EC,
                flags: 0xF246,
                ..Registers::default()
            },
            queue: vec![],
            status: 1,
        }
    );
    // The handler's saved AX and the CPU's IP, CS and FLAGS at SS:00F8.
    let interrupted_ip =
        u16::from(tape.memory.read(0x3FA)) | u16::from(tape.memory.read(0x3FB)) << 8;
    assert!(matches!(interrupted_ip, 0xE297 | 0xE29A | 0xE29C));
    for (address, word) in [
        (0x3F8, 0x0116),
        (0x3FA, interrupted_ip),
        (0x3FC, 0xF000),
        (0x3FE, 0xF246),
    ] {
        expect_onboard_word(expected_ram, address, word);
    }
    tape.memory.verify(expected_ram);
    verify_unseeded_ram(tape, expected_ram);
    println!("PASS: BIOS timer 0 raised IRQ0 through vector 08h after {irq_delay} clocks and reached F000:E2EC");
    late_post::run(
        program,
        tape,
        timer,
        controller,
        switches,
        expected_ram.iter().any(|&(address, _)| address == 0xF6000),
    )
}

fn check_boot_arithmetic(run: impl Fn(&Snapshot, bool) -> Result<Outcome>) -> Result<()> {
    for (bytes, initial, expected) in [
        (
            [0xD3, 0xC0],
            Registers {
                ax: 0x8123,
                cx: 4,
                flags: 0xF246,
                ..Registers::default()
            },
            Registers {
                ax: 0x1238,
                cx: 4,
                flags: 0xF246,
                ..Registers::default()
            },
        ),
        (
            [0xD1, 0xE8],
            Registers {
                ax: 0x8001,
                flags: 0xF202,
                ..Registers::default()
            },
            Registers {
                ax: 0x4000,
                flags: 0xFA07,
                ..Registers::default()
            },
        ),
        (
            [0xF7, 0xE6],
            Registers {
                ax: 512,
                si: 8,
                flags: 0xF203,
                ..Registers::default()
            },
            Registers {
                ax: 4096,
                si: 8,
                flags: 0xF202,
                ..Registers::default()
            },
        ),
        (
            [0xF7, 0xE6],
            Registers {
                ax: 0xFFFF,
                si: 0xFFFF,
                flags: 0xF202,
                ..Registers::default()
            },
            Registers {
                ax: 1,
                dx: 0xFFFE,
                si: 0xFFFF,
                flags: 0xFA03,
                ..Registers::default()
            },
        ),
    ] {
        let snapshot = Snapshot {
            regs: initial,
            ram: Vec::new(),
            queue: bytes.to_vec(),
        };
        assert_eq!(
            run(&snapshot, false)?,
            Outcome {
                regs: Registers { ip: 2, ..expected },
                queue: vec![],
                status: 1,
            },
            "disk arithmetic opcode {bytes:02X?}",
        );
    }
    Ok(())
}

fn check_dos_arithmetic(run: impl Fn(&Snapshot, bool) -> Result<Outcome>) -> Result<()> {
    let base = Registers {
        flags: 0xF202,
        ..Registers::default()
    };
    for (bytes, initial, expected) in [
        (
            &[0xFE, 0xC7][..],
            Registers {
                bx: 0x7F35,
                flags: 0xF203,
                ..base
            },
            Registers {
                bx: 0x8035,
                flags: 0xFA93,
                ..base
            },
        ),
        (
            &[0xFE, 0xC7][..],
            Registers { bx: 0xFF35, ..base },
            Registers {
                bx: 0x0035,
                flags: 0xF256,
                ..base
            },
        ),
        (
            &[0xF7, 0xF1][..],
            Registers {
                dx: 1,
                cx: 3,
                ..base
            },
            Registers {
                ax: 0x5555,
                dx: 1,
                cx: 3,
                ..base
            },
        ),
        (
            &[0xF7, 0xF1][..],
            Registers {
                ax: 0x3210,
                dx: 0xBEEF,
                cx: 0xE007,
                ..base
            },
            Registers {
                ax: 0xDA2F,
                dx: 0x1AC7,
                cx: 0xE007,
                ..base
            },
        ),
        (
            &[0xF6, 0xF6][..],
            Registers {
                ax: 0x0123,
                dx: 0x0818,
                ..base
            },
            Registers {
                ax: 0x0324,
                dx: 0x0818,
                ..base
            },
        ),
        (
            &[0x13, 0xC2][..],
            Registers {
                ax: 0xFFFF,
                flags: 0xF203,
                ..base
            },
            Registers {
                ax: 0,
                flags: 0xF257,
                ..base
            },
        ),
        (
            &[0x82, 0xC2, 0x30][..],
            Registers { dx: 0x1008, ..base },
            Registers { dx: 0x1038, ..base },
        ),
        (
            &[0x87, 0xDF][..],
            Registers {
                bx: 0x1234,
                di: 0x5678,
                ..base
            },
            Registers {
                bx: 0x5678,
                di: 0x1234,
                ..base
            },
        ),
        (
            &[0x27][..],
            Registers { ax: 0x129A, ..base },
            Registers {
                ax: 0x1200,
                flags: 0xF257,
                ..base
            },
        ),
        (
            &[0xD4, 0x0A][..],
            Registers { ax: 37, ..base },
            Registers { ax: 0x0307, ..base },
        ),
        (
            &[0xD5, 0x0A][..],
            Registers { ax: 0x0307, ..base },
            Registers {
                ax: 37,
                flags: 0xF202,
                ..base
            },
        ),
    ] {
        let snapshot = Snapshot {
            regs: initial,
            ram: Vec::new(),
            queue: bytes.to_vec(),
        };
        assert_eq!(
            run(&snapshot, false)?,
            Outcome {
                regs: Registers {
                    ip: bytes.len() as u16,
                    ..expected
                },
                queue: vec![],
                status: 1
            },
            "DOS arithmetic opcode {bytes:02X?}",
        );
    }
    Ok(())
}

fn load_bios(rom: &[u8], basic: Option<&[u8]>) -> Result<Snapshot> {
    let mut initial = cold_reset_snapshot(rom)?;
    if let Some(basic) = basic {
        if basic.len() != 0x8000 || basic.iter().all(|&byte| byte == 0) {
            return Err("expected the four IBM Cassette BASIC ROMs as a 32 KiB image".into());
        }
        initial.ram.extend(
            basic
                .iter()
                .enumerate()
                .map(|(index, &byte)| (0xF6000 + index as u32, byte)),
        );
        initial.ram.push((mda::Display::BASE + 4096, RAM_GUARD));
    }
    Ok(initial)
}

// Keep the compiled regions for the whole boot, including device stops and
// BF instruction-batch restarts. Both engines return the same device events.
enum Engine<'p> {
    Interpreter(&'p Program),
    Native(Box<bf_wasm::engine::jit::Jit<'p>>),
}

impl<'p> Engine<'p> {
    fn new(program: &'p Program, native: bool) -> Result<Self> {
        if native {
            Ok(Self::Native(Box::new(bf_wasm::engine::jit::Jit::new(
                program,
            )?)))
        } else {
            Ok(Self::Interpreter(program))
        }
    }

    fn run(&mut self, machine: &mut Machine, budget: u64) -> Result<Stop> {
        Ok(match self {
            Self::Interpreter(program) => machine.run(program, budget)?,
            Self::Native(jit) => jit.run(machine, budget)?,
        })
    }
}

fn main() -> Result<()> {
    let mut args = env::args_os().skip(1).peekable();
    if args.next_if(|arg| arg == "--check-biu").is_some() {
        let jit = args.next_if(|arg| arg == "--jit").is_some();
        let image = fs::read_to_string(args.next().ok_or("missing live timing image")?)?;
        let program = Program::parse(&image, true, false)?;
        return biu_tests::check(&mut Engine::new(&program, jit)?);
    }
    if args.next_if(|arg| arg == "--check-isa").is_some() {
        let image = fs::read_to_string(args.next().ok_or("missing snapshot-timing I/O image")?)?;
        return isa_tests::check(&Program::parse(&image, true, false)?);
    }
    if args.peek().is_some_and(|arg| arg == "--bench-ram-pass") {
        args.next();
        let source = fs::read_to_string(args.next().ok_or("missing expanded device runner")?)?;
        let bios = fs::read(args.next().ok_or("missing IBM 5150 BIOS ROM")?)?;
        if args.next().is_some() {
            return Err("unexpected RAM pass argument".into());
        }
        return bench_ram_pass(&Program::parse(&source, true, false)?, &bios);
    }
    if args.peek().is_some_and(|arg| {
        matches!(
            arg.to_str(),
            Some("--boot" | "--basica" | "--interactive" | "--profile-boot")
        )
    }) {
        let mode = match args.next().unwrap().to_str() {
            Some("--interactive") => late_post::BootMode::Interactive,
            Some("--profile-boot") => late_post::BootMode::Profile,
            Some("--basica") => late_post::BootMode::Basica,
            _ => late_post::BootMode::Dos,
        };
        let mut jit = false;
        let mut post = late_post::Post::Cold;
        while let Some(flag) = args.next_if(|arg| {
            matches!(
                arg.to_str(),
                Some("--jit" | "--save-post" | "--resume-post")
            )
        }) {
            match flag.to_str() {
                Some("--jit") => jit = true,
                _ => {
                    if !matches!(post, late_post::Post::Cold) {
                        return Err("select one POST checkpoint operation".into());
                    }
                    let path = args.next().ok_or("missing POST checkpoint path")?.into();
                    post = if flag == "--save-post" {
                        late_post::Post::Save(path)
                    } else {
                        late_post::Post::Resume(path)
                    };
                }
            }
        }
        let program = args.next().ok_or("missing expanded device runner")?;
        let bios = fs::read(args.next().ok_or("missing IBM 5150 BIOS ROM")?)?;
        let basic = fs::read(args.next().ok_or("missing Cassette BASIC ROM")?)?;
        let disk = fs::read(args.next().ok_or("missing raw 160 KiB disk image")?)?;
        if args.next().is_some() {
            return Err("unexpected boot argument".into());
        }
        if mode == late_post::BootMode::Profile && !matches!(post, late_post::Post::Cold) {
            return Err("boot profiling requires a cold reset".into());
        }
        let started = std::time::Instant::now();
        let program = Program::parse(&fs::read_to_string(program)?, true, false)?;
        if mode == late_post::BootMode::Profile {
            eprintln!(
                "PROFILE read and parse BF  wall={:.3}s",
                started.elapsed().as_secs_f64()
            );
        }
        return late_post::boot(
            &program,
            &load_bios(&bios, Some(&basic))?,
            disk,
            mode,
            jit,
            post,
        );
    }
    let step_path = args.next().ok_or("missing expanded single-step BF image")?;
    let run_path = args.next().ok_or("missing expanded multi-step BF image")?;
    let io_path = args.next().ok_or("missing expanded port-output BF image")?;
    let boot_sector = args.next().filter(|path| !path.is_empty());
    let bios_rom = args.next().filter(|path| !path.is_empty());
    let basic_rom = args.next().filter(|path| !path.is_empty());
    if let Some(image) = args.next() {
        let program = Program::parse(&fs::read_to_string(image)?, true, false)?;
        check_live_prefetch(&program)?;
        check_inflight_checkpoint(&program)?;
        check_locked_bus(&program)?;
        late_post::check_masked_dma(&program)?;
    }
    let source = fs::read_to_string(step_path)?;
    let run_source = fs::read_to_string(run_path)?;
    let io_source = fs::read_to_string(io_path)?;
    let mut input = serde_json::Deserializer::from_reader(io::BufReader::new(io::stdin().lock()))
        .into_iter::<Vec<Capture>>();
    let captures = input.next().ok_or("missing INC AX captures")??;
    let cmp_captures = input.next().ok_or("missing CMP captures")??;
    assert_eq!(captures.len(), 10_000, "expected the complete 40h fixture");
    assert_eq!(cmp_captures.len(), 151, "expected the unprefixed CMP form");
    assert!(cmp_captures
        .iter()
        .all(|c| c.bytes.len() == 5 && c.bytes[..2] == [0x80, 0xBF]));
    assert!(input.next().is_none(), "unexpected extra fixture data");

    let literal = Literal::parse(&source, LITERAL_STEP_BUDGET)?;
    let run_literal =
        |snapshot: &Snapshot, reset| step(snapshot, reset, |core, ram| literal.run(core, ram));
    check_instruction_clocks(|core, ram| literal.run(core, ram))?;
    check_prefetch(run_literal)?;
    check_backward_jump(run_literal)?;
    check_reset_instructions(run_literal)?;
    check_setup_arithmetic(run_literal)?;
    check_signed_word_add(run_literal)?;
    check_byte_rotates(run_literal)?;
    check_dma_instructions(run_literal)?;
    check_boot_arithmetic(run_literal)?;
    check_dos_arithmetic(run_literal)?;
    check_cmp_directed(run_literal)?;
    let (queued, low_fetch): (Vec<_>, Vec<_>) = captures
        .iter()
        .filter(|case| {
            !case.initial.queue.is_empty()
                || case
                    .initial
                    .ram
                    .iter()
                    .all(|&(address, _)| address <= LITERAL_MAX_ADDRESS)
        })
        .partition(|case| !case.initial.queue.is_empty());
    assert!(!queued.is_empty() && !low_fetch.is_empty());
    check_hardware(queued.iter().chain(&low_fetch).copied(), run_literal)?;
    println!(
        "PASS: literal BF, {} queued and {} low-address hardware states; directed prefetch case",
        queued.len(),
        low_fetch.len()
    );

    println!("PASS: literal BF, 7 directed CMP cases");

    let optimized = Program::parse(&source, true, false)?;
    let run_inc = |snapshot: &Snapshot, reset| {
        step(snapshot, reset, |core, ram| {
            run_optimized(&optimized, core, ram, false)
        })
    };
    check_high_addresses(run_inc)?;
    check_instruction_clocks(|core, ram| run_optimized(&optimized, core, ram, false))?;
    check_prefetch(run_inc)?;
    check_backward_jump(run_inc)?;
    check_reset_instructions(run_inc)?;
    check_setup_arithmetic(run_inc)?;
    check_signed_word_add(run_inc)?;
    check_byte_rotates(run_inc)?;
    check_dma_instructions(run_inc)?;
    check_boot_arithmetic(run_inc)?;
    check_dos_arithmetic(run_inc)?;
    check_hardware(&captures, run_inc)?;
    let run_cmp = |snapshot: &Snapshot, reset| {
        step(snapshot, reset, |core, ram| {
            run_optimized(&optimized, core, ram, true)
        })
    };
    check_cmp_directed(run_cmp)?;
    check_cmp_address_wrap(run_cmp)?;
    check_hardware(&cmp_captures, run_cmp)?;
    println!(
        "PASS: optimized BF, {} hardware states and 9 directed cases",
        captures.len()
    );
    println!(
        "PASS: optimized BF, {} CMP hardware states and 8 directed cases",
        cmp_captures.len()
    );
    println!("PASS: literal and optimized BF, far jump, Jcc and shift-count cases");
    check_word_wrap(&optimized)?;
    println!("PASS: signed jump, queue flush, word-offset wrap and wrapped INT stack");
    let literal_batch = Literal::parse(&run_source, LITERAL_BATCH_STEP_BUDGET)?;
    check_checksum_instructions(|core, ram| literal_batch.execute(core, ram))?;
    check_small_checksum(|core, ram| literal_batch.execute(core, ram))?;
    check_repeat_store(|core, ram| literal_batch.execute(core, ram))?;
    check_es_word_stores(|core, ram| literal_batch.execute(core, ram))?;
    verify_bootstrap(
        |core, ram| literal_batch.execute(core, ram),
        &smoke_bootstrap(),
        9,
        0,
        0x120,
    )?;
    println!("PASS: literal multi-step BF, relocated bootstrap and INT 13h stack frame");
    let io_program = Program::parse(&io_source, true, false)?;
    check_biu(&io_program)?;
    late_post::check_masked_dma(&io_program)?;
    check_port_output(|core, ram| literal_batch.execute(core, ram), &io_program)?;
    check_port_input(|core, ram| literal_batch.execute(core, ram), &io_program)?;
    check_pit_latch()?;
    check_pit_terminal_count()?;
    check_pit_square_wave()?;
    check_switch_ports()?;
    check_clock_wrap(&io_program)?;
    check_dma_registers()?;
    check_pic_registers()?;
    check_interrupt_boundary(&io_program)?;
    check_interruptible_store(&io_program, &[0xF3, 0xAA])?;
    check_interruptible_store(&io_program, &[0x26, 0xF3, 0xAA])?;
    check_interruptible_store(&io_program, &[0xF3, 0x26, 0xAA])?;
    println!("PASS: 8259A initialization and IRQ lifecycle, plus CPU interrupt shadow and IRET");
    println!("PASS: 8237A shared byte flip-flop, register data, masks and master clear");
    println!("PASS: pending port input, AL reply and nominal I/O clocks; 8253 latch and reload");
    println!("PASS: plain BF stops at OUT and the device adapter delivers each port write once");
    let optimized_batch = Program::parse(&run_source, true, false)?;
    let run_batch =
        |core, ram: &Ram| Ok(execute_optimized(&optimized_batch, core, ram)?.snapshot());
    check_checksum_instructions(run_batch)?;
    check_small_checksum(run_batch)?;
    check_string_store(run_batch)?;
    check_repeat_store(run_batch)?;
    check_es_word_stores(run_batch)?;
    println!("PASS: literal and optimized BF, ES override and backwards STOSW");
    check_physical_boundaries(run_batch)?;
    println!("PASS: LODSB reads consecutive physical bytes across physical block boundaries and 20-bit wrap");
    println!("PASS: literal and optimized REP STOSB, zero CX, both directions and IRQ restart");
    println!("PASS: STOSB uses ES, preserves FLAGS and CX, and wraps DI in both directions");
    println!("PASS: both BF engines, segment override, ADD flags, LOOP wrap, and zero/nonzero checksum return");
    verify_bootstrap(run_batch, &smoke_bootstrap(), 9, 0, 0x120)?;
    println!("PASS: optimized multi-step BF, relocated bootstrap and INT 13h stack frame");
    if let Some(path) = boot_sector {
        let mut sector = [0; 512];
        fs::File::open(path)?.read_exact(&mut sector)?;
        verify_bootstrap(run_batch, &sector, 0, 0x7C00, 0x7C00)?;
        println!(
            "PASS: supplied boot sector, 0000:7C00 to INT 13h at F000:EC59 in 14 instructions"
        );
    }
    if let Some(path) = bios_rom {
        let rom = fs::read(path)?;
        let basic = basic_rom.map(fs::read).transpose()?;
        let initial = load_bios(&rom, basic.as_deref())?;
        verify_cold_reset(run_batch, &initial)?;
        println!(
            "PASS: original 5150 ROM, FFFF:0000 through CPU POST to F000:E0B0 in 57 instructions"
        );
        let (checkpoint, mut switches) = check_bios_checksum(&io_program, &initial)?;
        check_bios_timer(&io_program, checkpoint, &initial.ram, &mut switches)?;
    }
    Ok(())
}
