use super::*;

#[path = "console.rs"]
mod console;

// Keep the compiled regions for the whole boot, including device stops and
// BF instruction-batch restarts. Both engines return the same device events.
enum Engine<'p> {
    Interpreter(&'p Program),
    Native(Box<bf_wasm::engine::jit::Jit<'p>>),
}

struct Runner<'p> {
    engine: Engine<'p>,
    profile: Option<BootProfile>,
}

struct BootProfile {
    start: std::time::Instant,
    previous: std::time::Instant,
    clock: u32,
    dispatches: u64,
    native: u64,
    bytes_out: u64,
    bus_digest: u64,
}

impl BootProfile {
    fn new() -> Self {
        let now = std::time::Instant::now();
        Self {
            start: now,
            previous: now,
            clock: 0,
            dispatches: 0,
            native: 0,
            bytes_out: 0,
            bus_digest: 0xcbf29ce484222325,
        }
    }
}

impl Runner<'_> {
    fn run(&mut self, machine: &mut Machine, budget: u64) -> Result<Stop> {
        let before = machine.dispatches();
        let stop = match &mut self.engine {
            Engine::Interpreter(program) => machine.run(program, budget)?,
            Engine::Native(jit) => jit.run(machine, budget)?,
        };
        if let Some(profile) = &mut self.profile {
            profile.dispatches += machine.dispatches() - before;
            if let Stop::Output(byte) = stop {
                // Covers address, data and device request bytes, including their timing.
                let clock = cpu_clock(|i| machine.read_cell(i));
                let event = (u64::from(clock) << 8) | u64::from(byte);
                profile.bus_digest = (profile.bus_digest ^ event).wrapping_mul(0x100000001b3);
                profile.bytes_out += 1;
            }
        }
        Ok(stop)
    }

    fn milestone(&mut self, phase: &str, machine: &Machine) {
        let Some(p) = &mut self.profile else { return };
        let now = std::time::Instant::now();
        let clock = cpu_clock(|i| machine.read_cell(i));
        let native = match &self.engine {
            Engine::Native(jit) => jit.stats().native_dispatches,
            Engine::Interpreter(_) => 0,
        };
        eprintln!("PROFILE {phase}  wall={:.3}s  total={:.3}s  guest_clocks={}  BF_dispatches={}  native_dispatches={}  output_bytes={}  bus_digest={:016x}",
            (now - p.previous).as_secs_f64(), (now - p.start).as_secs_f64(),
            clock.wrapping_sub(p.clock), p.dispatches, native - p.native, p.bytes_out, p.bus_digest);
        p.previous = now;
        p.clock = clock;
        p.native = native;
        p.dispatches = 0;
        p.bytes_out = 0;
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Board {
    memory: Memory,
    timer: TimerClock,
    pic: pic::Controller,
    ppi: ppi::SystemPorts,
    irq_vectors: Vec<u8>,
    keyboard_reads: Vec<u8>,
    checksums: Vec<u16>,
    display: mda::Display,
    display_status: [bool; 16],
    speaker: pit::Channel0,
    disk: fdc::Drive,
    dma: dma::Controller,
    conventional_bytes: u32,
    cassette_reads: Vec<u8>,
    speaker_data: Vec<bool>,
    nmi_enabled: bool,
}

impl Board {
    fn new(
        timer: TimerClock,
        pic: pic::Controller,
        ppi: ppi::SystemPorts,
        conventional_bytes: u32,
        memory: Memory,
    ) -> Board {
        Board {
            memory,
            timer,
            pic,
            ppi,
            conventional_bytes,
            irq_vectors: Vec::new(),
            keyboard_reads: Vec::new(),
            checksums: Vec::new(),
            display: mda::Display::default(),
            display_status: [false; 16],
            speaker: pit::Channel0::default(),
            disk: fdc::Drive::default(),
            dma: dma::Controller::default(),
            cassette_reads: Vec::new(),
            speaker_data: Vec::new(),
            nmi_enabled: false,
        }
    }

    fn answer(&mut self, access: DeviceAccess, clock: u32) -> Result<u8> {
        let value = self
            .service(access, clock)
            .map_err(|error| format!("at guest clock {clock}, {access:?}: {error}"))?
            .unwrap_or(0);
        self.memory
            .bus
            .answer(&[u8::from(self.disk.dma_active()), value]);
        Ok(value)
    }

    fn service(&mut self, access: DeviceAccess, clock: u32) -> Result<Option<u8>> {
        let ticks = self.timer.advance(clock);
        self.ppi.advance(clock);
        let port_b = self.ppi.port_b();
        if port_b & 1 != 0 {
            self.speaker.advance(ticks);
        }
        self.disk.advance_seek(clock);
        let transferred = access == DeviceAccess::BusGrant
            && self.disk.grant_dma(clock, &mut self.dma, |address, byte| {
                if address < self.conventional_bytes {
                    self.memory.write(address, byte);
                }
            });
        self.pic.set_irq(6, self.disk.irq());
        self.timer.drive_irq0(&mut self.pic);
        self.pic.set_irq(1, self.ppi.keyboard_irq());
        match access {
            DeviceAccess::BusGrant => Ok(Some(u8::from(transferred))),
            DeviceAccess::SampleIntr => Ok(Some(u8::from(self.pic.intr()))),
            DeviceAccess::AcknowledgeFirst => {
                self.pic.acknowledge_first()?;
                Ok(None)
            }
            DeviceAccess::AcknowledgeVector => {
                let vector = self.pic.acknowledge_vector()?;
                self.irq_vectors.push(vector);
                Ok(Some(vector))
            }
            DeviceAccess::Read(port) => {
                let value = match port {
                    0x00..=0x08 => self.dma.read(port)?,
                    0x21 => self.pic.read(port)?,
                    0x41 => self.timer.refresh.read_low()?,
                    0x40 => {
                        let byte = self.timer.system.read_count()?;
                        self.cassette_reads.push(byte);
                        byte
                    }
                    0x60 | 0x61 => self.ppi.read(port)?,
                    0x62 => {
                        let out = port_b & 1 == 0 || self.speaker.output();
                        let wrap = port_b & 8 != 0 && out;
                        self.ppi.read(port)? | (u8::from(wrap) << 4) | (u8::from(out) << 5)
                    }
                    0x3F4..=0x3F5 => self.disk.read(port)?,
                    0x201 | 0x278 | 0x378 | 0x2FA | 0x3FA => 0xFF,
                    0x3BA => {
                        let status = self
                            .display
                            .status(clock, |address| self.memory.read(address));
                        self.display_status[usize::from(status)] = true;
                        status
                    }
                    0x3BC..=0x3BE => self.display.read_parallel(port)?,
                    _ => return Err(format!("unexpected motherboard read from {port:04X}").into()),
                };
                self.pic.set_irq(6, self.disk.irq());
                if port == 0x60 {
                    self.keyboard_reads.push(value);
                }
                Ok(Some(value))
            }
            DeviceAccess::Write(PortWrite { port, value }) => {
                match port {
                    0x00..=0x0D | 0x81..=0x83 => self.dma.write(port, value)?,
                    0x20 | 0x21 => self.pic.write(port, value)?,
                    0x40 => self.timer.system.write_count(value)?,
                    0x41 => self.timer.refresh.write_low(value)?,
                    0x42 => self.speaker.write_count(value)?,
                    0x43 if matches!(value, 0x40 | 0x54) => self.timer.refresh.control(value)?,
                    0x43 if value == 0xB6 => self.speaker.control(0x36)?,
                    0x43 => self.timer.system.control(value)?,
                    0x61 | 0x63 => {
                        self.ppi.write(port, value, clock)?;
                        if port == 0x61 && (port_b ^ value) & 2 != 0 {
                            self.speaker_data.push(value & 2 != 0);
                        }
                    }
                    0x3F2 | 0x3F5 => self.disk.write(port, value, clock)?,
                    0x278 | 0x378 | 0x3D8 => {}
                    0xA0 => self.nmi_enabled = value & 0x80 != 0,
                    0x3B4 | 0x3B5 | 0x3B8 | 0x3B9 | 0x3BC | 0x3BE => {
                        self.display.write(port, value)?
                    }
                    _ => {
                        return Err(format!(
                            "unexpected motherboard write {value:02X} to {port:04X}"
                        )
                        .into())
                    }
                }
                self.timer.drive_irq0(&mut self.pic);
                self.pic.set_irq(1, self.ppi.keyboard_irq());
                self.pic.set_irq(6, self.disk.irq());
                Ok(None)
            }
        }
    }
}

// The BF program returns after a full instruction batch with interrupts disabled.
fn restart_batch(machine: &mut Machine) -> Result<()> {
    if machine.read_cell(STATUS) != 1 || machine.read_cell(STEP_COUNT) != 0 {
        return Err(format!("CPU stopped: {:?}", outcome(machine.tape())?).into());
    }
    let mut next = Machine::new(machine.tape_len())?;
    next.tape_mut().copy_from_slice(machine.tape());
    next.write_cell(STEP_COUNT, u16::MAX);
    *machine = next;
    Ok(())
}

fn reach(
    runner: &mut Runner,
    machine: &mut Machine,
    board: &mut Board,
    target: (u16, u16),
) -> Result<()> {
    let mut dispatches = 0;
    let (target_cs, target_ip) = target;
    loop {
        let before = machine.dispatches();
        let stop = board
            .memory
            .run(machine, 1_500_000_000, |m, b| runner.run(m, b))?;
        let access = stop.device()?;
        dispatches += machine.dispatches() - before;
        if dispatches > 30_000_000_000 {
            return Err(format!(
                "dispatch limit before {target_cs:04X}:{target_ip:04X}: {:?}",
                outcome(machine.tape())?
            )
            .into());
        }
        let Some((access, clock)) = access else {
            restart_batch(machine)
                .map_err(|error| format!("before {target_cs:04X}:{target_ip:04X}: {error}"))?;
            continue;
        };
        let mut reached = false;
        if access == DeviceAccess::SampleIntr {
            let cs = register(machine, CS);
            let ip = register(machine, IP);
            if cs == 0xF000 && ip == 0xE343 {
                assert_ne!(
                    register(machine, FLAGS) & 0x40,
                    0,
                    "BASIC ROM checksum failed"
                );
                board.checksums.push(register(machine, BX));
            }
            reached = (cs, ip) == target;
        }
        board.answer(access, clock)?;
        if reached {
            return Ok(());
        }
    }
}

pub(super) fn run(
    program: &Program,
    state: &TestState,
    timer: &mut TimerClock,
    pic: &mut pic::Controller,
    ppi: &mut ppi::SystemPorts,
    has_basic: bool,
) -> Result<()> {
    let mut runner = Runner {
        engine: Engine::Interpreter(program),
        profile: None,
    };
    let mut machine = Machine::new(CORE_CELLS)?;
    machine.tape_mut().copy_from_slice(&state.core);
    machine.write_cell(STEP_COUNT, u16::MAX);
    let mut board = Board::new(
        timer.clone(),
        pic.clone(),
        ppi.clone(),
        ONBOARD_RAM,
        state.memory.clone(),
    );
    reach(&mut runner, &mut machine, &mut board, (0xF000, 0xE33B))?;
    let tape = machine.tape();
    assert_eq!(outcome(tape)?.regs.bx as u8, 0xAA);
    assert_eq!(board.keyboard_reads, [0xAA]);
    assert_eq!(board.irq_vectors, [8, 9]);
    for i in 0..64 {
        assert_eq!(
            board.memory.read(0x40 + i),
            board.memory.read(0xFFF13 + i),
            "BIOS vector byte {i}"
        );
    }
    assert_eq!(board.pic.read(0x21)?, 0xFF);
    println!("PASS: BIOS copied the INT 10h–1Fh vectors, programmed the periodic system timer, and passed the keyboard check to F000:E33B");
    if !has_basic {
        return Ok(());
    }
    reach(&mut runner, &mut machine, &mut board, (0xF000, 0xE352))?;
    assert_eq!(board.checksums, [0x8000, 0xA000, 0xC000, 0xE000]);
    println!("PASS: original BIOS checksummed the four Cassette BASIC ROMs");
    check_video(&mut runner, &mut machine, &mut board)?;
    check_cassette(&mut runner, &mut machine, &mut board)?;
    check_diskette(&mut runner, &mut machine, &mut board)
}

fn check_video(runner: &mut Runner, machine: &mut Machine, board: &mut Board) -> Result<()> {
    reach(runner, machine, board, (0xF000, 0xE4C7))?;
    assert_eq!(board.display.mode(), 0x29);
    for bit in [1, 8] {
        assert!(board
            .display_status
            .iter()
            .enumerate()
            .any(|(value, &seen)| seen && value & bit == 0));
        assert!(board
            .display_status
            .iter()
            .enumerate()
            .any(|(value, &seen)| seen && value & bit != 0));
    }
    board.memory.verify(&[
        (mda::Display::BASE + 4096, RAM_GUARD),
        (0x413, 16),
        (0x414, 0),
    ]);
    for address in (mda::Display::BASE..mda::Display::BASE + 4096).step_by(2) {
        board.memory.verify(&[(address, 0x20), (address + 1, 0x07)]);
    }
    println!("PASS: original BIOS tested monochrome VRAM and status signals, initialized 80x25 text, and found 16 KiB of RAM");
    Ok(())
}

fn check_cassette(runner: &mut Runner, machine: &mut Machine, board: &mut Board) -> Result<()> {
    reach(runner, machine, board, (0xF000, 0xE56A))?;
    assert_eq!(board.keyboard_reads, [0xAA, 0x31, 0xAA, 0]);
    let ticks = &board.cassette_reads;
    assert_eq!(ticks.len(), 4);
    let elapsed = u16::from_le_bytes([ticks[0], ticks[1]])
        .wrapping_sub(u16::from_le_bytes([ticks[2], ticks[3]]));
    assert!((0x410..0x540).contains(&elapsed));
    for i in 0..96 {
        assert_eq!(
            board.memory.read(0x20 + i),
            board.memory.read(0xFFEF3 + i),
            "runtime vector byte {i}"
        );
    }
    println!("PASS: BIOS passed its final keyboard check and cassette wrap timing and installed the runtime IRQ vectors");
    Ok(())
}

fn check_diskette(runner: &mut Runner, machine: &mut Machine, board: &mut Board) -> Result<()> {
    reach(runner, machine, board, (0xF000, 0xE6F2))?;
    use fdc::Command::*;
    assert_eq!(
        board.disk.commands,
        [
            SenseInterrupt,
            Specify(0xCF, 0x02),
            Recalibrate,
            SenseInterrupt,
            Seek(1),
            SenseInterrupt,
            Seek(0x22),
            SenseInterrupt
        ]
    );
    assert_eq!(
        board
            .irq_vectors
            .iter()
            .filter(|&&vector| vector == 0x0E)
            .count(),
        4
    );
    assert!(!board.disk.motor());
    assert!(board.nmi_enabled);
    assert_eq!(board.speaker_data, [true, false]);
    board.memory.verify(&[
        (0x408, 0xBC),
        (0x409, 0x03),
        (0x411, 0x40),
        (0x41A, 0x1E),
        (0x41C, 0x1E),
        (0x441, 0),
    ]);
    println!("PASS: original BIOS reset, recalibrated and sought the diskette drive, beeped once, and completed POST at F000:E6F2");
    Ok(())
}

pub(super) enum Post {
    Cold,
    Save(std::path::PathBuf),
    Resume(std::path::PathBuf),
}

const BOOT_RAM: u32 = 32 * 1024;
const BOOTSTRAP: (u16, u16) = (0xF000, 0xE6F2);

fn verify_post(machine: &Machine, board: &Board) -> Result<()> {
    if (register(machine, CS), register(machine, IP)) != BOOTSTRAP
        || board.conventional_bytes != BOOT_RAM
        || board.memory.read(0x413) != (BOOT_RAM / 1024) as u8
        || board.memory.read(0x414) != 0
        || board.memory.read(0x410) & 1 == 0
        || board.checksums != [0x8000, 0xA000, 0xC000, 0xE000]
    {
        return Err("unexpected state at the 5150 BIOS bootstrap entry".into());
    }
    Ok(())
}

#[derive(PartialEq)]
pub(super) enum BootMode {
    Interactive,
    Dos,
    Basica,
    Profile,
}

pub(super) fn boot(
    program: &Program,
    initial: &Snapshot,
    disk: Vec<u8>,
    mode: BootMode,
    jit: bool,
    post: Post,
) -> Result<()> {
    let engine = if jit {
        Engine::Native(Box::new(bf_wasm::engine::jit::Jit::new(program)?))
    } else {
        Engine::Interpreter(program)
    };
    let (mut machine, mut board) = if let Post::Resume(path) = &post {
        let mut input = io::BufReader::new(fs::File::open(path)?);
        let cells = CORE_CELLS;
        let machine = Machine::read_checkpoint(program, &mut input, cells)?;
        let board: Board = serde_json::from_reader(input)?;
        let valid_memory = board.memory.bytes().len() == 1 << 20;
        if machine.tape_len() != cells || !valid_memory {
            return Err("POST checkpoint memory layout differs".into());
        }
        verify_post(&machine, &board)?;
        (machine, board)
    } else {
        let (memory, machine) = Memory::initialize([0; CORE_CELLS], &initial.ram)?;
        // Two populated banks, monochrome display, one drive, no expansion RAM.
        let board = Board::new(
            TimerClock::new(0),
            pic::Controller::default(),
            ppi::SystemPorts::new(0x35, 0),
            BOOT_RAM,
            memory,
        );
        (machine, board)
    };
    board.disk.mount(disk.clone())?;
    let mut runner = Runner {
        engine,
        profile: (mode == BootMode::Profile).then(BootProfile::new),
    };
    if mode == BootMode::Interactive && !matches!(post, Post::Save(_)) {
        let resumed = matches!(post, Post::Resume(_));
        return console::run(&mut runner, &mut machine, &mut board, resumed);
    }
    if matches!(post, Post::Resume(_)) {
        println!("Resumed verified POST at F000:E6F2. Running the BIOS diskette bootstrap...");
    } else {
        eprintln!("Cold reset. Running the BIOS power-on self-test...");
        reach(&mut runner, &mut machine, &mut board, (0xF000, 0xE33B))?;
        runner.milestone("early POST", &machine);
        reach(&mut runner, &mut machine, &mut board, BOOTSTRAP)?;
        runner.milestone("remaining POST", &machine);
        verify_post(&machine, &board)?;
        println!(
            "PASS: original BIOS completed cold POST with 32 KiB and a mounted 160 KiB diskette"
        );
        if let Post::Save(path) = post {
            use std::io::Write;
            let mut output = io::BufWriter::new(fs::File::create(path)?);
            machine.write_checkpoint(program, &mut output)?;
            serde_json::to_writer(&mut output, &board)?;
            output.flush()?;
            return Ok(());
        }
    }

    reach(&mut runner, &mut machine, &mut board, (0, 0x7C00))?;
    for (offset, &byte) in disk[..fdc::SECTOR_BYTES].iter().enumerate() {
        assert_eq!(board.memory.read(0x7C00 + offset as u32), byte);
    }
    assert_eq!(
        board.disk.commands.last(),
        Some(&fdc::Command::ReadData {
            cylinder: 0,
            sector: 1
        })
    );
    assert_eq!(board.dma.channels()[2].count.current, 0xFFFF);
    assert_ne!(board.dma.read(8)? & 4, 0);
    reach(&mut runner, &mut machine, &mut board, (0, 0x7C31))?;
    println!("PASS: BIOS boot read through DMA channel 2 and the Brainfuck CPU executed the original disk sector's first jump");
    reach(&mut runner, &mut machine, &mut board, (0x60, 0))?;
    let start = 7 * fdc::SECTOR_BYTES;
    let length = 20 * fdc::SECTOR_BYTES;
    for (offset, &byte) in disk[start..start + length].iter().enumerate() {
        assert_eq!(board.memory.read(0x600 + offset as u32), byte);
    }
    println!(
        "PASS: PC DOS checked the system directory, read 20 sectors and handed off to IBMBIO.COM"
    );
    reach(&mut runner, &mut machine, &mut board, (0xB1, 0))?;
    println!("PASS: IBMBIO.COM initialized the BIOS interface and entered the DOS kernel");
    reach(&mut runner, &mut machine, &mut board, (0x2B1, 0x100))?;
    let shell_load = physical(0x2B1, 0x100);
    for (offset, &byte) in disk[0x3000..0x3040].iter().enumerate() {
        assert_eq!(board.memory.read(shell_load + offset as u32), byte);
    }
    println!("PASS: DOS loaded COMMAND.COM from disk and entered its first instruction");
    let date_prompt = wait_for_console(&mut runner, &mut machine, &mut board, |screen| {
        screen
            .iter()
            .any(|line| line.contains("Enter today's date"))
    })?;
    println!(
        "{}",
        date_prompt
            .iter()
            .find(|line| line.contains("Enter today's date"))
            .unwrap()
    );
    // August 12, 1981, typed using XT set 1 make and break codes.
    for code in [0x09, 0x0C, 0x02, 0x03, 0x0C, 0x09, 0x02, 0x1C] {
        board.ppi.queue_key(code);
    }
    wait_for_console(&mut runner, &mut machine, &mut board, |screen| {
        screen
            .iter()
            .rev()
            .find(|line| !line.is_empty())
            .is_some_and(|line| line == "A>")
    })?;
    runner.milestone("DOS to A>", &machine);
    println!("PASS: original COMMAND.COM reached A>");
    if mode == BootMode::Basica {
        return check_basica(&mut runner, &mut machine, &mut board);
    }
    for code in [0x20, 0x17, 0x13, 0x1C] {
        board.ppi.queue_key(code);
    }
    let directory = wait_for_console(&mut runner, &mut machine, &mut board, |screen| {
        screen.iter().any(|line| line.starts_with("DONKEY"))
            && screen.iter().any(|line| line.starts_with("COMM "))
            && screen
                .iter()
                .rev()
                .find(|line| !line.is_empty())
                .is_some_and(|line| line == "A>")
    })?;
    assert!(board
        .keyboard_reads
        .ends_with(&[0x20, 0xA0, 0x17, 0x97, 0x13, 0x93, 0x1C, 0x9C]));
    runner.milestone("DIR to A>", &machine);
    for line in directory.iter().filter(|line| !line.is_empty()) {
        println!("{line}");
    }
    println!("PASS: original PC DOS 1.00 ran DIR and returned to A>");
    if mode == BootMode::Profile {
        return Ok(());
    }
    // The second line uses DOS's previous-command buffer and executes INC BH.
    for code in [0x20, 0x17, 0x13] {
        board.ppi.queue_key(code);
    }
    wait_for_console(&mut runner, &mut machine, &mut board, |screen| {
        screen
            .iter()
            .rev()
            .find(|line| !line.is_empty())
            .is_some_and(|line| line.eq_ignore_ascii_case("A>dir"))
    })?;
    board.ppi.queue_key(0x1C);
    wait_for_console(&mut runner, &mut machine, &mut board, |screen| {
        screen == directory.as_slice()
    })?;
    println!("PASS: DOS accepted input after DIR and ran a second DIR to completion");
    Ok(())
}

fn check_basica(runner: &mut Runner, machine: &mut Machine, board: &mut Board) -> Result<()> {
    for code in [0x30, 0x1e, 0x1f, 0x17, 0x2e, 0x1e, 0x1c] {
        // BASICA, Enter
        board.ppi.queue_key(code);
    }
    let mut entered = false;
    let start = cpu_clock(|i| machine.read_cell(i));
    loop {
        // BASIC uses its own keyboard loop. Observe the same MDA screen as the terminal.
        for _ in 0..4096 {
            match board
                .memory
                .run(machine, 100_000_000, |m, b| runner.run(m, b))?
            {
                BusStop::Device(access, clock) => {
                    board.answer(access, clock)?;
                }
                BusStop::Budget => {}
                BusStop::Halted => restart_batch(machine)?,
            }
        }
        let screen = board.display.text(|a| board.memory.read(a));
        if !entered
            && screen.iter().any(|line| line.starts_with("Version A1.00"))
            && screen.iter().any(|line| line.trim() == "Ok")
        {
            for code in [0x19, 0x13, 0x17, 0x31, 0x14, 0x39, 0x03, 0x4e, 0x03, 0x1c] {
                // PRINT 2+2, Enter
                board.ppi.queue_key(code);
            }
            entered = true;
        }
        if entered
            && screen.windows(3).any(|lines| {
                lines[0].trim().eq_ignore_ascii_case("print 2+2")
                    && lines[1].trim() == "4"
                    && lines[2].trim() == "Ok"
            })
        {
            println!("PASS: IBM BASICA A1.00 executed PRINT 2+2, displayed 4 and returned to Ok");
            return Ok(());
        }
        if cpu_clock(|i| machine.read_cell(i)).wrapping_sub(start) > 20_000_000 {
            return Err(format!(
                "BASICA timed out at {:04X}:{:04X}\n{}",
                register(machine, CS),
                register(machine, IP),
                screen.join("\n")
            )
            .into());
        }
    }
}

fn wait_for_console(
    runner: &mut Runner,
    machine: &mut Machine,
    board: &mut Board,
    ready: impl Fn(&[String]) -> bool,
) -> Result<Vec<String>> {
    // The BIOS reaches this NOP with IF set between polls of its key buffer.
    const KEYBOARD_WAIT: (u16, u16) = (0xF000, 0xE847);
    let start = cpu_clock(|index| machine.read_cell(index));
    loop {
        reach(runner, machine, board, KEYBOARD_WAIT)?;
        if !board.ppi.keyboard_pending() {
            let screen = board.display.text(|address| board.memory.read(address));
            if ready(&screen) {
                return Ok(screen);
            }
        }
        let now = cpu_clock(|index| machine.read_cell(index));
        if now.wrapping_sub(start) > 20_000_000 {
            return Err("timed out waiting for expected DOS console text".into());
        }
    }
}

/// No interrupt poll or port access separates these two guest memory loads.
pub(super) fn check_masked_dma(program: &Program) -> Result<()> {
    let mut code = vec![0xA0, 0x00, 0x02]; // MOV AL,[0200h] before DMA is due
    code.extend([0x90; 64]);
    code.extend([0xA2, 0x01, 0x02, 0xA0, 0x00, 0x02]); // save first AL, then reread
    let initial = Snapshot {
        regs: Registers {
            ip: 0x1000,
            flags: 0xF002,
            ..Registers::default()
        },
        queue: vec![],
        ram: code
            .into_iter()
            .enumerate()
            .map(|(i, byte)| (0x1000 + i as u32, byte))
            .collect(),
    };
    let mut core = initial_core(&initial, false);
    core[IRQ_POLL] = 1;
    core[STEP_COUNT] = 67;
    core[CPU_CLOCK] = 64;
    let (memory, mut machine) = Memory::initialize(core, &initial.ram)?;
    let mut board = Board::new(
        TimerClock::new(64),
        pic::Controller::default(),
        ppi::SystemPorts::new(0x35, 0),
        BOOT_RAM,
        memory,
    );
    let mut media = vec![0; 160 * 1024];
    media[0] = 0x5A;
    board.disk.mount(media)?;
    board.dma.write(0x0B, 0x46)?;
    for byte in [0, 2] {
        board.dma.write(4, byte)?;
    }
    for byte in [0, 0] {
        board.dma.write(5, byte)?;
    }
    board.dma.write(0x0A, 2)?;
    board.disk.write(0x3F2, 0x1C, 0)?;
    board.disk.advance_seek(64);
    for byte in [0x66, 0, 0, 0, 1, 2, 1, 0x2A, 0xFF] {
        board.service(
            DeviceAccess::Write(PortWrite {
                port: 0x3F5,
                value: byte,
            }),
            64,
        )?;
    }
    machine.write_cell(DMA_ACTIVE, u16::from(board.disk.dma_active()));
    let mut transfers = 0;
    loop {
        let stop = board
            .memory
            .run(&mut machine, STEP_BUDGET, |m, b| Ok(m.run(program, b)?))?;
        if stop == BusStop::Halted {
            break;
        }
        let (access, clock) = stop.device()?.unwrap();
        assert_eq!(access, DeviceAccess::BusGrant);
        transfers += usize::from(board.answer(access, clock)?);
    }
    assert_eq!(transfers, 1);
    assert_eq!(machine.read_cell(STATUS), 1);
    assert_eq!(register(&machine, AX), 0x5A);
    assert_eq!(register(&machine, FLAGS), 0xF002);
    board.memory.verify(&[(0x200, 0x5A), (0x201, 0)]);
    println!("PASS: BIU granted diskette DMA before a masked-interrupt RAM load");
    Ok(())
}
