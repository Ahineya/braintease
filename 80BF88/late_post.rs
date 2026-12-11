use super::*;

struct Board<'a> {
    timer: &'a mut TimerClock,
    pic: &'a mut pic::Controller,
    ppi: &'a mut ppi::SystemPorts,
    irq_vectors: Vec<u8>,
    keyboard_reads: Vec<u8>,
}

impl Board<'_> {
    fn service(&mut self, access: DeviceAccess, clock: u32) -> Result<Option<u8>> {
        self.timer.advance(clock);
        self.ppi.advance(clock);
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
                    0x21 => self.pic.read(port)?,
                    0x60..=0x62 => self.ppi.read(port)?,
                    _ => return Err(format!("unexpected POST read from {port:04X}").into()),
                };
                if port == 0x60 {
                    self.keyboard_reads.push(value);
                }
                Ok(Some(value))
            }
            DeviceAccess::Write(PortWrite { port, value }) => {
                match port {
                    0x20 | 0x21 => self.pic.write(port, value)?,
                    0x40 => self.timer.system.write_count(value)?,
                    0x43 => self.timer.system.control(value)?,
                    0x61 | 0x63 => self.ppi.write(port, value, clock)?,
                    _ => {
                        return Err(
                            format!("unexpected POST write {value:02X} to {port:04X}").into()
                        )
                    }
                }
                self.timer.drive_irq0(self.pic);
                self.pic.set_irq(1, self.ppi.keyboard_irq());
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

fn reach(program: &Program, machine: &mut Machine, board: &mut Board, target: u16) -> Result<()> {
    let start = machine.dispatches();
    loop {
        let Some(access) = next_device_access(program, machine, STEP_BUDGET)? else {
            return Err(format!(
                "POST stopped before F000:{target:04X}: {:?}",
                outcome(machine.tape())?
            )
            .into());
        };
        if machine.dispatches() - start > 4_000_000_000 {
            return Err(format!(
                "POST dispatch limit before F000:{target:04X}: {:?}",
                outcome(machine.tape())?
            )
            .into());
        }
        let reached = access == DeviceAccess::SampleIntr
            && register(machine, IP) == target
            && register(machine, CS) == 0xF000;
        if let Some(value) = board.service(access, cpu_clock(|index| machine.read_cell(index)))? {
            machine.write_cell(PORT_VALUE, u16::from(value));
        }
        if machine.read_cell(STEP_COUNT) < 32 {
            machine.write_cell(STEP_COUNT, u16::MAX);
        }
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
    let mut board = Board {
        timer,
        pic,
        ppi,
        irq_vectors: Vec::new(),
        keyboard_reads: Vec::new(),
    };
    reach(program, &mut machine, &mut board, 0xE33B)?;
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
    Ok(())
}
