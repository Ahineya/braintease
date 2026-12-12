// Architectural projections of the V2 silicon captures. The test runner owns
// the comparison and the external port replies. The BF image executes the guest.
use super::*;

#[derive(Deserialize)]
struct Case {
    group: String,
    idx: usize,
    name: String,
    initial: Snapshot,
    regs: Registers,
    ram: Vec<(u32, u8)>,
    mask: u16,
    ports: Vec<(bool, u16, u8)>,
    memory_bus: Option<Vec<(bool, u32, u8)>>,
    #[serde(default)]
    length: usize,
}

fn replay(program: &Program, case: &Case) -> Result<()> {
    let mut core = initial_core(&case.initial, false);
    core[STEP_COUNT] = 1;
    let mut ports = case.ports.iter();
    let mut machine = TestMachine::new(core, &case.initial.ram)?;
    let mut requests = Vec::new();
    resume_device_io_observed(
        program,
        &mut machine,
        STEP_BUDGET,
        |access, _| match (access, ports.next()) {
            (DeviceAccess::Read(port), Some(&(false, expected, byte))) if port == expected => {
                Ok(DeviceReply::Input(byte))
            }
            (DeviceAccess::Write(event), Some(&(true, port, value)))
                if event == (PortWrite { port, value }) =>
            {
                Ok(DeviceReply::Complete)
            }
            other => Err(format!("unexpected port transfer {other:?}").into()),
        },
        |request| {
            if case.memory_bus.is_some() && !matches!(request, Request::Device(..)) {
                requests.push(request);
            }
        },
    )?;
    let state = outcome(machine.tape())?;
    let mut actual = state.regs;
    let mut expected = case.regs;
    actual.flags &= case.mask;
    expected.flags &= case.mask;
    if state.status != 1 || actual != expected || ports.next().is_some() {
        return Err(format!(
            "status {} actual {actual:?}, expected {expected:?}",
            state.status
        )
        .into());
    }
    let mut expected_ram = Memory::new(&case.initial.ram);
    let masks = saved_flag_masks(case);
    if let Some(transfers) = &case.memory_bus {
        check_memory_bus(case, &requests, transfers, &expected_ram, &masks)?;
    }
    for &(address, value) in &case.ram {
        expected_ram.write(address, value);
    }
    for (address, mask) in masks {
        expected_ram.write(
            address,
            expected_ram.read(address) & mask | machine.memory.read(address) & !mask,
        );
    }
    if expected_ram.bytes() != machine.memory.bytes() {
        let address = expected_ram
            .bytes()
            .iter()
            .zip(machine.memory.bytes())
            .position(|(expected, actual)| expected != actual)
            .unwrap() as u32;
        return Err(format!(
            "RAM {address:05X} = {:02X}, expected {:02X}",
            machine.memory.read(address),
            expected_ram.read(address)
        )
        .into());
    }
    Ok(())
}

// A divide error can change undefined flag bits before saving FLAGS.
fn saved_flag_masks(case: &Case) -> Vec<(u32, u8)> {
    let regs = &case.initial.regs;
    if matches!(case.group.as_str(), "F6.6" | "F6.7" | "F7.6" | "F7.7")
        && case.regs.sp == regs.sp.wrapping_sub(6)
    {
        return case
            .mask
            .to_le_bytes()
            .into_iter()
            .enumerate()
            .map(|(offset, mask)| {
                (
                    physical(regs.ss, regs.sp.wrapping_sub(2).wrapping_add(offset as u16)),
                    mask,
                )
            })
            .collect();
    }
    Vec::new()
}

fn check_memory_bus(
    case: &Case,
    requests: &[Request],
    transfers: &[(bool, u32, u8)],
    initial_ram: &Memory,
    masks: &[(u32, u8)],
) -> Result<()> {
    // Snapshot timing fetches only the instruction bytes absent from its supplied queue.
    // The silicon trace may prefetch beyond this instruction at any point.
    let regs = &case.initial.regs;
    let queued = case.initial.queue.len().min(case.length);
    let fetches: Vec<_> = (queued..case.length)
        .map(|i| physical(regs.cs, regs.ip.wrapping_add(i as u16)))
        .collect();
    if requests.len() != fetches.len() + transfers.len() {
        return Err(format!(
            "{} bus transfers, expected {} fetches and {} data transfers",
            requests.len(),
            fetches.len(),
            transfers.len()
        )
        .into());
    }
    // A demand fetch and an operand read can use the same physical address.
    // Keep both interpretations until the remaining bus transfers disambiguate.
    let mut positions = vec![0];
    let mut next = Vec::new();
    let mut written = std::collections::BTreeMap::new();
    for (index, request) in requests.iter().enumerate() {
        let (write, address, value) = match *request {
            Request::Read(address) => (
                false,
                address,
                written
                    .get(&address)
                    .copied()
                    .unwrap_or_else(|| initial_ram.read(address)),
            ),
            Request::Write(address, value) => {
                written.insert(address, value);
                (true, address, value)
            }
            Request::Device(..) => unreachable!(),
        };
        let mask = masks
            .iter()
            .find(|(a, _)| write && *a == address)
            .map_or(0xff, |(_, m)| *m);
        next.clear();
        for &fetch in &positions {
            if transfers
                .get(index - fetch)
                .is_some_and(|&(w, a, v)| w == write && a == address && (v ^ value) & mask == 0)
            {
                next.push(fetch);
            }
            if !write && fetches.get(fetch) == Some(&address) {
                next.push(fetch + 1);
            }
        }
        if next.is_empty() {
            return Err(
                format!("unmatched transfer {index}: {request:?} value {value:02X}").into(),
            );
        }
        next.dedup();
        std::mem::swap(&mut positions, &mut next);
    }
    Ok(())
}

// The frame overwrites vector 3 itself. A core that pushes first jumps to
// the caller's CS and FLAGS as though they were the vector's IP and CS.
fn check_vector_stack_alias(program: &Program) -> Result<()> {
    let initial = Snapshot {
        regs: Registers {
            cs: 0x2222,
            ip: 0x300,
            sp: 0x10,
            flags: 0xf202,
            ..Registers::default()
        },
        queue: vec![0xcc],
        ram: vec![(12, 0x34), (13, 0x12), (14, 0x78), (15, 0x56)],
    };
    let mut core = initial_core(&initial, false);
    core[STEP_COUNT] = 1;
    let mut machine = execute_device_io(program, core, &initial.ram, STEP_BUDGET, |access, _| {
        Err(format!("unexpected device access {access:?}").into())
    })?;
    let state = outcome(machine.tape())?;
    assert_eq!(
        (state.status, state.regs.cs, state.regs.ip, state.regs.sp),
        (1, 0x5678, 0x1234, 10)
    );
    machine.memory.verify(&[
        (10, 1),
        (11, 3),
        (12, 0x22),
        (13, 0x22),
        (14, 0x02),
        (15, 0xf2),
    ]);
    println!("PASS: INT 3 latched its vector before its stack frame overwrote the IVT");
    Ok(())
}

// V2 omits HLT, WAIT, POP CS and LOCK. This stream also checks that a halted
// CPU with IF set keeps polling and saves the byte after HLT as its return IP.
fn check_halt_and_prefixes(program: &Program) -> Result<()> {
    let regs = Registers {
        ip: 0x100,
        sp: 0x300,
        flags: 0xf202,
        ..Registers::default()
    };
    let mut ram = vec![(0x300, 0x10), (0x80, 0x00), (0x81, 0x04), (0x400, 0x43)]; // vector 20h -> INC BX
    for (base, bytes) in [
        (0x100, &[0x0f][..]),
        (0x201, &[0x9b, 0xf0, 0xf1, 0x40, 0xf4, 0x48]),
    ] {
        for (i, byte) in bytes.iter().enumerate() {
            ram.push((base + i as u32, *byte));
        }
    }
    let initial = Snapshot {
        regs,
        ram,
        queue: vec![],
    };
    let mut core = initial_core(&initial, false);
    core[IRQ_POLL] = 1;
    core[STEP_COUNT] = 7;
    let mut polls = 0;
    let mut machine = execute_device_io(program, core, &initial.ram, STEP_BUDGET, |access, _| {
        Ok(match access {
            DeviceAccess::SampleIntr => {
                polls += 1;
                DeviceReply::Input(u8::from(polls == 6))
            }
            DeviceAccess::AcknowledgeFirst => DeviceReply::Complete,
            DeviceAccess::AcknowledgeVector => DeviceReply::Input(0x20),
            other => return Err(format!("unexpected device access {other:?}").into()),
        })
    })?;
    let state = outcome(machine.tape())?;
    assert_eq!(state.status, 1);
    assert_eq!(
        (state.regs.cs, state.regs.ip, state.regs.ax, state.regs.bx),
        (0, 0x401, 1, 1)
    );
    machine
        .memory
        .verify(&[(0x2fc, 0x06), (0x2fd, 0x01), (0x2fe, 0x10)]);
    println!("PASS: POP CS, WAIT, both LOCK prefixes and HLT wakeup through INTR");
    Ok(())
}

fn check_trap(program: &Program) -> Result<()> {
    let initial = Snapshot {
        regs: Registers {
            ax: 0x5a,
            cx: 2,
            sp: 0x300,
            di: 0x500,
            ip: 0x100,
            flags: 0xf002,
            ..Registers::default()
        },
        queue: vec![0x9d, 0x3e, 0xf3, 0xaa], // POPF, DS: REP STOSB
        ram: vec![(0x300, 0x02), (0x301, 0xf1), (5, 4)], // TF set, vector 1 -> 0000:0400
    };
    let mut core = initial_core(&initial, false);
    core[STEP_COUNT] = 2;
    let mut machine = execute_device_io(program, core, &initial.ram, STEP_BUDGET, |access, _| {
        Err(format!("unexpected device access {access:?}").into())
    })?;
    let regs = outcome(machine.tape())?.regs;
    assert_eq!(
        (regs.ip, regs.sp, regs.cx, regs.di, regs.flags),
        (0x400, 0x2fc, 1, 0x501, 0xf002)
    );
    machine.memory.verify(&[
        (0x500, 0x5a),
        (0x501, 0),
        (0x2fc, 0x02),
        (0x2fd, 0x01),
        (0x300, 0x02),
        (0x301, 0xf1),
    ]);
    println!("PASS: POPF enabled single stepping and a partial REP saved the last prefix at INT 1");
    Ok(())
}

fn check_word_ports(program: &Program) -> Result<()> {
    let initial = Snapshot {
        regs: Registers {
            dx: 0xffff,
            flags: 0xf002,
            ..Registers::default()
        },
        queue: vec![0xed, 0xef],
        ram: vec![],
    }; // IN AX,DX; OUT DX,AX
    let mut core = initial_core(&initial, false);
    core[STEP_COUNT] = 2;
    let mut seen = Vec::new();
    let mut machine = execute_device_io(program, core, &initial.ram, STEP_BUDGET, |access, _| {
        seen.push(access);
        Ok(match access {
            DeviceAccess::Read(0xffff) => DeviceReply::Input(0x34),
            DeviceAccess::Read(0) => DeviceReply::Input(0x12),
            DeviceAccess::Write(_) => DeviceReply::Complete,
            other => return Err(format!("unexpected device access {other:?}").into()),
        })
    })?;
    assert_eq!(
        seen,
        [
            DeviceAccess::Read(0xffff),
            DeviceAccess::Read(0),
            DeviceAccess::Write(PortWrite {
                port: 0xffff,
                value: 0x34
            }),
            DeviceAccess::Write(PortWrite {
                port: 0,
                value: 0x12
            })
        ]
    );
    assert_eq!(outcome(machine.tape())?.regs.ax, 0x1234);
    println!("PASS: word IN and OUT wrapped the second byte from port FFFFh to 0000h");
    Ok(())
}

pub(super) fn check(program: &Program) -> Result<()> {
    let cases: Vec<Case> = serde_json::from_reader(io::BufReader::new(io::stdin().lock()))?;
    let mut failed = std::collections::BTreeMap::new();
    let mut groups = std::collections::BTreeSet::new();
    for case in &cases {
        groups.insert(&case.group);
        if let Err(error) = replay(program, case) {
            let count = failed.entry(&case.group).or_insert(0usize);
            *count += 1;
            if *count <= 5 {
                eprintln!("{} #{} {}: {error}", case.group, case.idx, case.name);
            }
        }
    }
    if !failed.is_empty() {
        return Err(format!(
            "{} of {} hardware captures failed: {failed:?}",
            failed.values().sum::<usize>(),
            cases.len()
        )
        .into());
    }
    println!(
        "PASS: {} silicon captures across {} opcode groups",
        cases.len(),
        groups.len()
    );
    check_vector_stack_alias(program)?;
    check_halt_and_prefixes(program)?;
    check_trap(program)?;
    check_word_ports(program)
}
