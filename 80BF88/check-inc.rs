use bf_wasm::engine::{Machine, Program, Stop};
use serde::Deserialize;
use std::{env, error::Error, fs, io};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

// Tape layout in 8088.bfm. Register bits and address lines are LSB-first.
const RESET: usize = 0;
const STATUS: usize = 1;
const QUEUE_COUNT: usize = 3;
const QUEUE_START: usize = 4;
const CORE_HEADER: usize = 10;
const STRIDE: usize = 16;
const AX: usize = 0;
const CS: usize = 1;
const IP: usize = 2;
const FLAGS: usize = 3;
const BX: usize = 12;
const DS: usize = 13;
const RAM_BASE: usize = CORE_HEADER + 20 * STRIDE;
const RAM_STRIDE: usize = 6;
const RAM_BYTE: usize = 5;
// Use the character-by-character oracle on actual low-address captures.
const LITERAL_MAX_ADDRESS: u32 = 0x03FF;
const STEP_BUDGET: u64 = 1_000_000;
const LITERAL_STEP_BUDGET: u64 = 10_000_000;

type Core = [u16; RAM_BASE];

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
struct Registers {
    ax: u16,
    bx: u16,
    cs: u16,
    ds: u16,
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

fn run_optimized(
    program: &Program,
    core: Core,
    ram: &[(u32, u8)],
    check_unseeded_ram: bool,
) -> Result<Core> {
    let mut machine = Machine::new(tape_size(ram))?;
    initialize(machine.tape_mut(), core, ram);
    match machine.run(program, STEP_BUDGET)? {
        Stop::Halted if machine.pointer() == 0 => {
            let tape = machine.tape();
            verify_ram(tape, ram);
            if check_unseeded_ram {
                let observed = tape[ram_cell(0)..]
                    .iter()
                    .step_by(RAM_STRIDE)
                    .filter(|&&byte| byte != 0)
                    .count();
                let initialized = ram.iter().filter(|&&(_, byte)| byte != 0).count();
                assert_eq!(observed, initialized, "CMP changed an unseeded RAM byte");
            }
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
        (BX, regs.bx),
        (CS, regs.cs),
        (DS, regs.ds),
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
        bx: sample_bits(&tape, BX, 16) as u16,
        cs: sample_bits(&tape, CS, 16) as u16,
        ds: sample_bits(&tape, DS, 16) as u16,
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

fn physical(segment: u16, offset: u16) -> u32 {
    ((u32::from(segment) << 4) + u32::from(offset)) & 0xF_FFFF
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

    let initial = Snapshot {
        regs,
        ram: vec![
            (physical(regs.cs, regs.ip), 0x80),
            (physical(regs.cs, regs.ip + 1), 0xBE),
        ],
        queue: vec![],
    };
    assert_eq!(
        run(&initial, false)?,
        Outcome {
            regs: Registers {
                ip: regs.ip + 2,
                ..regs
            },
            queue: vec![],
            status: 2,
        },
        "unsupported ModR/M stops before displacement fetch"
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
    };
    // IP crosses FFFF. BX+8088 wraps to 0020, and FFFF:0020 wraps to 00010.
    check_cmp_case(run, regs, 0x8088, 0x00, 0xBF, 0)
}

fn main() -> Result<()> {
    let path = env::args_os()
        .nth(1)
        .ok_or("usage: bf8088-check <expanded BF> < fixtures-stream")?;
    let source = fs::read_to_string(path)?;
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

    let literal = Literal::parse(&source)?;
    let run_literal =
        |snapshot: &Snapshot, reset| step(snapshot, reset, |core, ram| literal.run(core, ram));
    check_prefetch(run_literal)?;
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
    check_prefetch(run_inc)?;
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
        "PASS: optimized BF with hooks disabled, {} hardware states and 9 directed cases",
        captures.len()
    );
    println!(
        "PASS: optimized BF with hooks disabled, {} CMP hardware states and 8 directed cases",
        cmp_captures.len()
    );
    Ok(())
}
