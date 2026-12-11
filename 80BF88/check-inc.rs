use bf_wasm::engine::{Machine, Program, Stop};
use serde::Deserialize;
use std::{env, error::Error, fs, io};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

// Tape layout in 8088.bfm. Register bits and address lines are LSB-first.
const RESET: usize = 0;
const STATUS: usize = 1;
const QUEUE_COUNT: usize = 3;
const QUEUE_START: usize = 4;
const CORE_HEADER: usize = 9;
const STRIDE: usize = 12;
const AX: usize = 0;
const CS: usize = 1;
const IP: usize = 2;
const FLAGS: usize = 3;
const RAM_BASE: usize = CORE_HEADER + 20 * STRIDE;
const RAM_STRIDE: usize = 6;
const RAM_BYTE: usize = 5;
// Use the character-by-character oracle on actual low-address captures.
const LITERAL_MAX_ADDRESS: u32 = 0x03FF;
const STEP_BUDGET: u64 = 1_000_000;
const LITERAL_STEP_BUDGET: u64 = 10_000_000;

type Core = [u16; RAM_BASE];

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
struct Registers {
    ax: u16,
    cs: u16,
    ip: u16,
    flags: u16,
}

#[derive(Deserialize)]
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

// Place the captured bytes on the tape before execution, as a ROM/program
// loader would. Each runner only receives the initial cells.
fn ram_cell(address: u32) -> usize {
    assert!(address <= 0xF_FFFF);
    RAM_BASE + address as usize * RAM_STRIDE + RAM_BYTE
}

fn initialize(tape: &mut [u16], core: Core, ram: &[(u32, u8)]) {
    tape[..RAM_BASE].copy_from_slice(&core);
    for &(address, value) in ram {
        tape[ram_cell(address)] = u16::from(value);
    }
}

fn tape_size(ram: &[(u32, u8)]) -> usize {
    ram_cell(ram.iter().map(|&(address, _)| address).max().unwrap_or(0)) + 1
}

fn verify_ram(tape: &[u16], ram: &[(u32, u8)]) {
    for &(address, value) in ram {
        assert_eq!(
            tape[ram_cell(address)],
            u16::from(value),
            "RAM at {address:05X}"
        );
    }
}

struct Literal {
    code: Vec<u8>,
    jumps: Vec<usize>,
}

impl Literal {
    fn parse(source: &str) -> Result<Self> {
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
                b'+' | b'-' | b'<' | b'>' => {}
                _ => return Err(format!("unexpected command at offset {pc}").into()),
            }
        }
        if !opens.is_empty() {
            return Err("unmatched opening bracket".into());
        }
        Ok(Self { code, jumps })
    }

    fn run(&self, core: Core, ram: &[(u32, u8)]) -> Result<Core> {
        let mut tape = vec![0; tape_size(ram)];
        initialize(&mut tape, core, ram);
        let (mut pc, mut pointer) = (0, 0usize);
        for _ in 0..LITERAL_STEP_BUDGET {
            match self.code.get(pc) {
                None if pointer == 0 => {
                    verify_ram(&tape, ram);
                    return Ok(tape[..RAM_BASE].try_into()?);
                }
                None => return Err(format!("finished at tape cell {pointer}").into()),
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
        Err("literal step exceeded budget".into())
    }
}

fn run_optimized(program: &Program, core: Core, ram: &[(u32, u8)]) -> Result<Core> {
    let mut machine = Machine::new(tape_size(ram))?;
    initialize(machine.tape_mut(), core, ram);
    match machine.run(program, STEP_BUDGET)? {
        Stop::Halted if machine.pointer() == 0 => {
            let tape = machine.tape();
            verify_ram(tape, ram);
            Ok(tape[..RAM_BASE].try_into()?)
        }
        stop => Err(format!("unexpected stop {stop:?} at cell {}", machine.pointer()).into()),
    }
}

fn step(
    initial: &Snapshot,
    reset: bool,
    run: impl FnOnce(Core, &[(u32, u8)]) -> Result<Core>,
) -> Result<Outcome> {
    let mut tape = [0; RAM_BASE];
    let regs = initial.regs;
    for (lane, value) in [
        (AX, regs.ax),
        (CS, regs.cs),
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
    let tape = run(tape, &initial.ram)?;
    let regs = Registers {
        ax: sample_bits(&tape, AX, 16) as u16,
        cs: sample_bits(&tape, CS, 16) as u16,
        ip: sample_bits(&tape, IP, 16) as u16,
        flags: sample_bits(&tape, FLAGS, 16) as u16,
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
        assert!(case.final_state.ram.is_empty(), "INC AX must not write RAM");

        // Verify our single dequeue. The hardware snapshots include additional
        // prefetch events, so their final queue is not a conformance assertion here.
        assert_eq!(
            outcome.queue,
            initial.queue.get(1..).unwrap_or_default(),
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

    initial.ram[0].1 = 0x90;
    let actual = run(&initial, true)?;
    assert_eq!(
        actual,
        Outcome {
            regs: Registers {
                cs: 0xFFFF,
                ip: 1,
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

fn main() -> Result<()> {
    let path = env::args_os()
        .nth(1)
        .ok_or("usage: bf8088-check <expanded BF> < captures.json")?;
    let source = fs::read_to_string(path)?;
    let captures: Vec<Capture> = serde_json::from_reader(io::BufReader::new(io::stdin().lock()))?;
    assert_eq!(captures.len(), 10_000, "expected the complete 40h fixture");

    let literal = Literal::parse(&source)?;
    let run_literal =
        |snapshot: &Snapshot, reset| step(snapshot, reset, |core, ram| literal.run(core, ram));
    check_prefetch(run_literal)?;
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

    let optimized = Program::parse(&source, true, false)?;
    let run_optimized = |snapshot: &Snapshot, reset| {
        step(snapshot, reset, |core, ram| {
            run_optimized(&optimized, core, ram)
        })
    };
    check_high_addresses(run_optimized)?;
    check_prefetch(run_optimized)?;
    check_hardware(&captures, run_optimized)?;
    println!(
        "PASS: optimized BF with hooks disabled, {} hardware states and 9 directed cases",
        captures.len()
    );
    Ok(())
}
