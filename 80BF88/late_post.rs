use super::*;

#[path = "console.rs"]
mod console;

struct Board<'a> {
    timer: &'a mut TimerClock,
    pic: &'a mut pic::Controller,
    ppi: &'a mut ppi::SystemPorts,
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

impl Board<'_> {
    fn new<'a>(
        timer: &'a mut TimerClock,
        pic: &'a mut pic::Controller,
        ppi: &'a mut ppi::SystemPorts,
        conventional_bytes: u32,
    ) -> Board<'a> {
        Board {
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

    fn answer(&mut self, access: DeviceAccess, machine: &mut Machine) -> Result<()> {
        if let Some(value) = self
            .service(access, cpu_clock(|index| machine.read_cell(index)), machine)
            .map_err(|error| {
                format!(
                    "at {:04X}:{:04X} {access:?}: {error}",
                    register(machine, CS),
                    register(machine, IP)
                )
            })?
        {
            machine.write_cell(PORT_VALUE, u16::from(value));
        }
        if machine.read_cell(STEP_COUNT) < 32 {
            machine.write_cell(STEP_COUNT, u16::MAX);
        }
        Ok(())
    }

    fn service(
        &mut self,
        access: DeviceAccess,
        clock: u32,
        machine: &mut Machine,
    ) -> Result<Option<u8>> {
        let ticks = self.timer.advance(clock);
        self.ppi.advance(clock);
        let port_b = self.ppi.port_b();
        if port_b & 1 != 0 {
            self.speaker.advance(ticks);
        }
        self.disk.advance(clock, &mut self.dma, |address, byte| {
            if address < self.conventional_bytes {
                machine.write_cell(ram_cell(address), u16::from(byte));
            }
        });
        self.pic.set_irq(6, self.disk.irq());
        self.timer.drive_irq0(self.pic);
        self.pic.set_irq(1, self.ppi.keyboard_irq());
        match access {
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
                            .status(clock, |address| machine.read_cell(ram_cell(address)) as u8);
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
                self.timer.drive_irq0(self.pic);
                self.pic.set_irq(1, self.ppi.keyboard_irq());
                self.pic.set_irq(6, self.disk.irq());
                Ok(None)
            }
        }
    }
}

fn register(machine: &Machine, lane: usize) -> u16 {
    (0..16).fold(0, |value, bit| {
        value | machine.read_cell(CORE_HEADER + bit * STRIDE + lane) << bit
    })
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
    program: &Program,
    machine: &mut Machine,
    board: &mut Board,
    target: (u16, u16),
) -> Result<()> {
    let mut dispatches = 0;
    let (target_cs, target_ip) = target;
    loop {
        let before = machine.dispatches();
        let access = next_device_access(program, machine, 1_500_000_000)?;
        dispatches += machine.dispatches() - before;
        if dispatches > 30_000_000_000 {
            return Err(format!(
                "dispatch limit before {target_cs:04X}:{target_ip:04X}: {:?}",
                outcome(machine.tape())?
            )
            .into());
        }
        let Some(access) = access else {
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
        board.answer(access, machine)?;
        if reached {
            return Ok(());
        }
    }
}

pub(super) fn run(
    program: &Program,
    tape: &[u16],
    timer: &mut TimerClock,
    pic: &mut pic::Controller,
    ppi: &mut ppi::SystemPorts,
) -> Result<()> {
    let mut machine = Machine::new(tape.len())?;
    machine.tape_mut().copy_from_slice(tape);
    machine.write_cell(STEP_COUNT, u16::MAX);
    let mut board = Board::new(timer, pic, ppi, ONBOARD_RAM);
    reach(program, &mut machine, &mut board, (0xF000, 0xE33B))?;
    let tape = machine.tape();
    assert_eq!(outcome(tape)?.regs.bx as u8, 0xAA);
    assert_eq!(board.keyboard_reads, [0xAA]);
    assert_eq!(board.irq_vectors, [8, 9]);
    for i in 0..64 {
        assert_eq!(
            tape[ram_cell(0x40 + i)],
            tape[ram_cell(0xFFF13 + i)],
            "BIOS vector byte {i}"
        );
    }
    assert_eq!(board.pic.read(0x21)?, 0xFF);
    println!("PASS: BIOS copied the INT 10h–1Fh vectors, programmed the periodic system timer, and passed the keyboard check to F000:E33B");
    if machine.tape_len() <= ram_cell(0xF6000) {
        return Ok(());
    }
    reach(program, &mut machine, &mut board, (0xF000, 0xE352))?;
    assert_eq!(board.checksums, [0x8000, 0xA000, 0xC000, 0xE000]);
    println!("PASS: original BIOS checksummed the four Cassette BASIC ROMs");
    check_video(program, &mut machine, &mut board)?;
    check_cassette(program, &mut machine, &mut board)?;
    check_diskette(program, &mut machine, &mut board)
}

fn check_video(program: &Program, machine: &mut Machine, board: &mut Board) -> Result<()> {
    reach(program, machine, board, (0xF000, 0xE4C7))?;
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
    let tape = machine.tape();
    verify_ram(
        tape,
        &[
            (mda::Display::BASE + 4096, RAM_GUARD),
            (0x413, 16),
            (0x414, 0),
        ],
    );
    for address in (mda::Display::BASE..mda::Display::BASE + 4096).step_by(2) {
        verify_ram(tape, &[(address, 0x20), (address + 1, 0x07)]);
    }
    println!("PASS: original BIOS tested monochrome VRAM and status signals, initialized 80x25 text, and found 16 KiB of RAM");
    Ok(())
}

fn check_cassette(program: &Program, machine: &mut Machine, board: &mut Board) -> Result<()> {
    reach(program, machine, board, (0xF000, 0xE56A))?;
    assert_eq!(board.keyboard_reads, [0xAA, 0x31, 0xAA, 0]);
    let ticks = &board.cassette_reads;
    assert_eq!(ticks.len(), 4);
    let elapsed = u16::from_le_bytes([ticks[0], ticks[1]])
        .wrapping_sub(u16::from_le_bytes([ticks[2], ticks[3]]));
    assert!((0x410..0x540).contains(&elapsed));
    let tape = machine.tape();
    for i in 0..96 {
        assert_eq!(
            tape[ram_cell(0x20 + i)],
            tape[ram_cell(0xFFEF3 + i)],
            "runtime vector byte {i}"
        );
    }
    println!("PASS: BIOS passed its final keyboard check and cassette wrap timing and installed the runtime IRQ vectors");
    Ok(())
}

fn check_diskette(program: &Program, machine: &mut Machine, board: &mut Board) -> Result<()> {
    reach(program, machine, board, (0xF000, 0xE6F2))?;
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
    verify_ram(
        machine.tape(),
        &[
            (0x408, 0xBC),
            (0x409, 0x03),
            (0x411, 0x40),
            (0x41A, 0x1E),
            (0x41C, 0x1E),
            (0x441, 0),
        ],
    );
    println!("PASS: original BIOS reset, recalibrated and sought the diskette drive, beeped once, and completed POST at F000:E6F2");
    Ok(())
}

pub(super) fn boot(
    program: &Program,
    initial: &Snapshot,
    disk: Vec<u8>,
    interactive: bool,
) -> Result<()> {
    const BOOT_RAM: u32 = 32 * 1024;
    let mut machine = Machine::new(tape_size(&initial.ram))?;
    initialize(
        machine.tape_mut(),
        initial_core(initial, true),
        &initial.ram,
    );
    machine.write_cell(IRQ_POLL, 1);
    machine.write_cell(STEP_COUNT, u16::MAX);
    let mut timer = TimerClock::new(0);
    let mut pic = pic::Controller::default();
    // Two populated banks, monochrome display, one drive, no expansion RAM.
    let mut ppi = ppi::SystemPorts::new(0x35, 0);
    let mut board = Board::new(&mut timer, &mut pic, &mut ppi, BOOT_RAM);
    if interactive {
        board.disk.mount(disk)?;
        return console::run(program, &mut machine, &mut board);
    }
    board.disk.mount(disk.clone())?;
    eprintln!("Cold reset. Running the BIOS power-on self-test (several minutes)...");

    reach(program, &mut machine, &mut board, (0xF000, 0xE33B))?;
    reach(program, &mut machine, &mut board, (0xF000, 0xE6F2))?;
    verify_ram(
        machine.tape(),
        &[(0x413, (BOOT_RAM / 1024) as u8), (0x414, 0)],
    );
    assert_ne!(machine.read_cell(ram_cell(0x410)) & 1, 0);
    assert_eq!(board.checksums, [0x8000, 0xA000, 0xC000, 0xE000]);
    println!("PASS: original BIOS completed cold POST with 32 KiB and a mounted 160 KiB diskette");

    reach(program, &mut machine, &mut board, (0, 0x7C00))?;
    for (offset, &byte) in disk[..fdc::SECTOR_BYTES].iter().enumerate() {
        assert_eq!(
            machine.read_cell(ram_cell(0x7C00 + offset as u32)),
            u16::from(byte)
        );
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
    reach(program, &mut machine, &mut board, (0, 0x7C31))?;
    println!("PASS: BIOS boot read through DMA channel 2 and the Brainfuck CPU executed the original disk sector's first jump");
    reach(program, &mut machine, &mut board, (0x60, 0))?;
    let start = 7 * fdc::SECTOR_BYTES;
    let length = 20 * fdc::SECTOR_BYTES;
    for (offset, &byte) in disk[start..start + length].iter().enumerate() {
        assert_eq!(
            machine.read_cell(ram_cell(0x600 + offset as u32)),
            u16::from(byte)
        );
    }
    println!(
        "PASS: PC DOS checked the system directory, read 20 sectors and handed off to IBMBIO.COM"
    );
    reach(program, &mut machine, &mut board, (0xB1, 0))?;
    println!("PASS: IBMBIO.COM initialized the BIOS interface and entered the DOS kernel");
    reach(program, &mut machine, &mut board, (0x2B1, 0x100))?;
    let shell_load = physical(0x2B1, 0x100);
    for (offset, &byte) in disk[0x3000..0x3040].iter().enumerate() {
        assert_eq!(
            machine.read_cell(ram_cell(shell_load + offset as u32)),
            u16::from(byte)
        );
    }
    println!("PASS: DOS loaded COMMAND.COM from disk and entered its first instruction");
    let date_prompt = wait_for_console(program, &mut machine, &mut board, |screen| {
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
    wait_for_console(program, &mut machine, &mut board, |screen| {
        screen
            .iter()
            .rev()
            .find(|line| !line.is_empty())
            .is_some_and(|line| line == "A>")
    })?;
    println!("PASS: original COMMAND.COM reached A>");
    for code in [0x20, 0x17, 0x13, 0x1C] {
        board.ppi.queue_key(code);
    }
    let directory = wait_for_console(program, &mut machine, &mut board, |screen| {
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
    for line in directory.iter().filter(|line| !line.is_empty()) {
        println!("{line}");
    }
    println!("PASS: original PC DOS 1.00 ran DIR and returned to A>");
    Ok(())
}

fn wait_for_console(
    program: &Program,
    machine: &mut Machine,
    board: &mut Board,
    ready: impl Fn(&[String]) -> bool,
) -> Result<Vec<String>> {
    // The BIOS reaches this NOP with IF set between polls of its key buffer.
    const KEYBOARD_WAIT: (u16, u16) = (0xF000, 0xE847);
    let start = cpu_clock(|index| machine.read_cell(index));
    loop {
        reach(program, machine, board, KEYBOARD_WAIT)?;
        if !board.ppi.keyboard_pending() {
            let screen = board
                .display
                .text(|address| machine.read_cell(ram_cell(address)) as u8);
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
