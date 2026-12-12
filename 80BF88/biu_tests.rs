use super::*;

// (clock relative to the first QS indication, transaction kind, address at ALE).
type Start = (i32, u8, u32);

#[derive(Deserialize)]
struct Capture {
    idx: usize,
    bytes: Vec<u8>,
    initial: Snapshot,
    queue: Vec<u8>,
    regs: Registers,
    mask: u16,
    clocks: u32,
    starts: Vec<Start>,
    ports: Vec<(bool, u16, u8)>,
}

fn replay(engine: &mut Engine, case: &Capture) -> Result<(Outcome, u32, Vec<Start>)> {
    let core = initial_core(&case.initial, false);
    let mut machine = Machine::new(CORE_CELLS)?;
    machine.tape_mut().copy_from_slice(&core);
    let mut memory = Memory::new(&case.initial.ram);
    // The hardware rig serves instruction bytes followed by NOPs on CODE,
    // even when a MEMR from the very same address returns another value.
    let mut code = case.bytes.iter().copied().skip(case.initial.queue.len());
    let mut code_reply = None;
    let mut starts = Vec::new();
    let mut samples = Vec::new();
    let mut frame = Vec::new();
    let mut ports = case.ports.iter();
    let mut budget = 400_000_000;
    loop {
        let before = machine.dispatches();
        let stop = engine.run(&mut machine, budget)?;
        budget -= machine.dispatches() - before;
        match stop {
            Stop::Output(b)
                if !frame.is_empty() || (memory.bus.idle() && (9..=13).contains(&b)) =>
            {
                frame.push(b);
                if frame.len() == 4 {
                    let clock = cpu_clock(|i| machine.read_cell(i)) as i32 - 1;
                    let address = u32::from_be_bytes([0, frame[1], frame[2], frame[3]]);
                    starts.push((clock, frame[0], address));
                    frame.clear();
                }
            }
            Stop::Output(b) => {
                let device = memory.output(b, &mut |request| {
                    let (kind, address) = match request {
                        Request::Read(address) => {
                            if starts.last().is_none_or(|event| event.1 == 9) {
                                code_reply = Some(code.next().unwrap_or(0x90));
                            }
                            (10, address)
                        }
                        Request::Write(address, _) => (11, address),
                        Request::Device(DeviceAccess::Read(port), _) => (12, u32::from(port)),
                        Request::Device(DeviceAccess::Write(w), _) => (13, u32::from(w.port)),
                        _ => return,
                    };
                    samples.push((
                        cpu_clock(|i| machine.read_cell(i)) as i32 - 1,
                        kind,
                        address,
                    ));
                })?;
                if let Some((access, _)) = device {
                    match (access, ports.next()) {
                        (DeviceAccess::Read(p), Some(&(false, port, byte))) if p == port => {
                            memory.bus.answer(&[0, byte])
                        }
                        (DeviceAccess::Write(w), Some(&(true, port, value)))
                            if w == (PortWrite { port, value }) =>
                        {
                            memory.bus.answer(&[0, 0])
                        }
                        other => return Err(format!("unexpected port {other:?}").into()),
                    }
                }
            }
            Stop::Input => {
                let reply = memory.bus.receive()?;
                machine.provide_input(code_reply.take().unwrap_or(reply))?;
            }
            Stop::Halted if memory.bus.idle() && frame.is_empty() && ports.len() == 0 => break,
            other => return Err(format!("unexpected timing replay stop {other:?}").into()),
        }
    }
    let clocks = cpu_clock(|i| machine.read_cell(i)) - 1;
    let mut sampled = samples.into_iter();
    if case.initial.queue.is_empty() {
        let regs = case.initial.regs;
        if sampled.next() != Some((-1, 10, physical(regs.cs, regs.ip))) {
            return Err("missing opcode at capture setup".into());
        }
    }
    // Check the real motherboard transactions against the independent ALE
    // tap, including the partial transactions at both observation boundaries.
    let expected_samples = starts
        .iter()
        .filter(|(clock, _, _)| clock + 3 <= clocks as i32)
        .map(|&(clock, kind, address)| (clock + 3, if kind == 9 { 10 } else { kind }, address));
    for expected in expected_samples {
        let actual = sampled.next();
        if actual != Some(expected) {
            return Err(format!(
                "case {} T3 transaction {actual:?}, expected {expected:?}",
                case.idx
            )
            .into());
        }
    }
    if let Some(extra) = sampled.next() {
        return Err(format!("case {} unexpected T3 transaction {extra:?}", case.idx).into());
    }
    Ok((outcome(machine.tape())?, clocks, starts))
}

fn describe_start(start: Option<&Start>) -> String {
    match start {
        Some((clock, kind, address)) => {
            let name = ["CODE", "MEMR", "MEMW", "IOR", "IOW"][usize::from(*kind - 9)];
            format!("{name} {address:05X}h at clock {clock}")
        }
        None => "end of trace".to_owned(),
    }
}

fn compare(engine: &mut Engine, case: &Capture, diagnose: bool) -> Result<[bool; 4]> {
    let (out, clocks, events) = replay(engine, case)?;
    let mut actual = out.regs;
    let mut expected = case.regs;
    actual.flags &= case.mask;
    expected.flags &= case.mask;
    if out.status != 1 || actual != expected {
        return Err(format!(
            "case {} status {}, retired {actual:?}, expected {expected:?}",
            case.idx, out.status
        )
        .into());
    }
    let first = usize::from(case.initial.queue.is_empty());
    if first != 0 && events.first().map(|e| (e.0, e.1)) != Some((-1, 9)) {
        return Err("missing initial in-flight code fetch".into());
    }
    let actual = &events[first..];
    let queue_ok = out.queue == case.queue;
    let length_ok = clocks == case.clocks;
    let bus_ok = length_ok && actual == case.starts;
    let exact = queue_ok && bus_ok;
    if !exact && diagnose {
        let i = actual
            .iter()
            .zip(&case.starts)
            .take_while(|(a, b)| a == b)
            .count();
        eprintln!(
            "#{} queue {:?} / {:?}, clocks {clocks} / {}, T1 {} / {} (actual / chip)",
            case.idx,
            out.queue,
            case.queue,
            case.clocks,
            describe_start(actual.get(i)),
            describe_start(case.starts.get(i))
        );
    }
    Ok([queue_ok, length_ok, bus_ok, exact])
}

pub(super) fn check(engine: &mut Engine) -> Result<()> {
    let cases: Vec<Capture> = serde_json::from_reader(io::BufReader::new(io::stdin().lock()))?;
    let mut counts = [0usize; 5];
    let mut replay_errors = 0;
    for case in &cases {
        let diagnose = counts[0] - counts[4] < 2;
        counts[0] += 1;
        match compare(engine, case, diagnose) {
            Ok(matches) => {
                for (counter, pass) in counts[1..].iter_mut().zip(matches) {
                    *counter += usize::from(pass);
                }
            }
            Err(error) => {
                if replay_errors < 2 {
                    eprintln!("#{} replay error: {error}", case.idx);
                }
                replay_errors += 1;
            }
        }
    }
    if replay_errors != 0 {
        eprintln!("{replay_errors} captures failed the transfer or retirement checks");
    }
    println!(
        "{} {} {} {} {}",
        counts[0], counts[1], counts[2], counts[3], counts[4]
    );
    if counts[4] != counts[0] {
        return Err(format!("{} timing captures differ", counts[0] - counts[4]).into());
    }
    Ok(())
}
