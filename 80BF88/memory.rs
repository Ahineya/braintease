use super::*;

// In the host image the hook pointer encodes two BF register lanes. Cell zero
// remains the motherboard port/interrupt interface used by both images.
const DATA_BYTE: usize = 2;
const BUS_POINTERS: usize = STRIDE * STRIDE;

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) enum Memory {
    Tape,
    Host(Vec<u8>),
}

impl Memory {
    pub(super) fn tape_cells(host: bool, image: &Ram) -> usize {
        if host {
            RAM_BASE.max(1 + BUS_POINTERS)
        } else {
            tape_size(image)
        }
    }

    pub(super) fn initialize(host: bool, core: Core, image: &Ram) -> Result<(Self, Machine)> {
        let mut machine = Machine::new(Self::tape_cells(host, image))?;
        if !host {
            initialize(machine.tape_mut(), core, image);
            return Ok((Self::Tape, machine));
        }
        machine.tape_mut()[..RAM_BASE].copy_from_slice(&core);
        let mut bytes = vec![0; 1 << 20];
        for &(address, byte) in image {
            bytes[address as usize] = byte;
        }
        Ok((Self::Host(bytes), machine))
    }

    pub(super) fn read(&self, machine: &Machine, address: u32) -> u8 {
        match self {
            Self::Tape => {
                u8::try_from(machine.read_cell(ram_cell(address))).expect("non-byte RAM cell")
            }
            Self::Host(bytes) => bytes[address as usize],
        }
    }

    pub(super) fn write(&mut self, machine: &mut Machine, address: u32, byte: u8) {
        match self {
            Self::Tape => machine.write_cell(ram_cell(address), u16::from(byte)),
            Self::Host(bytes) => bytes[address as usize] = byte,
        }
    }

    pub(super) fn verify(&self, machine: &Machine, expected: &Ram) {
        for &(address, byte) in expected {
            assert_eq!(self.read(machine, address), byte, "RAM at {address:05X}");
        }
    }

    // Service internal bus cycles within the caller's dispatch budget. External
    // stops still reach the motherboard at the exact same guest instruction.
    pub(super) fn run(
        &mut self,
        machine: &mut Machine,
        mut budget: u64,
        mut execute: impl FnMut(&mut Machine, u64) -> Result<Stop>,
    ) -> Result<Stop> {
        let Self::Host(bytes) = self else {
            return execute(machine, budget);
        };
        loop {
            let before = machine.dispatches();
            let stop = execute(machine, budget)?;
            let pointer = machine.pointer();
            if pointer == 0 || !matches!(stop, Stop::Hook(b'?' | b'!')) {
                return Ok(stop);
            }
            if pointer > BUS_POINTERS {
                return Err(format!("invalid memory bus selector at cell {pointer}").into());
            }
            let lanes = pointer - 1;
            let address = physical(
                register(machine, lanes / STRIDE),
                register(machine, lanes % STRIDE),
            );
            if stop == Stop::Hook(b'?') {
                machine.write_cell(DATA_BYTE, u16::from(bytes[address as usize]));
            } else {
                bytes[address as usize] = u8::try_from(machine.read_cell(DATA_BYTE))?;
                machine.write_cell(DATA_BYTE, 0);
            }
            budget -= machine.dispatches() - before;
            if budget == 0 {
                return Ok(Stop::Budget);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_bus_wraps_aliases_and_yields_to_the_board() -> Result<()> {
        let mut core = [0; RAM_BASE];
        drive_bits(&mut core, CS, 0xFFFF);
        drive_bits(&mut core, IP, 0x0010); // FFFF:0010 aliases DS:SI at zero.
        drive_bits(&mut core, DI, 0x000F); // FFFF:000F is the last byte.
        let (mut memory, mut machine) = Memory::initialize(true, core, &[(0xFFFFF, 0xE7)])?;
        memory.write(&mut machine, 0, 0x40); // A DMA write before the CPU fetches.

        // Read the fetched opcode into DATA_BYTE, increment it on the BF tape,
        // store through the alias, then read the neighbor and stop at a real IN.
        fn bus(segment: usize, offset: usize, marker: char) -> String {
            let pointer = 1 + segment * STRIDE + offset;
            format!("{}{marker}{}", ">".repeat(pointer), "<".repeat(pointer))
        }
        let source = format!(
            "{}>>+<<{}>>[<+>-]<<{}?",
            bus(CS, IP, '?'),
            bus(DS, SI, '!'),
            bus(CS, DI, '?')
        );
        let program = Program::parse(&source, true, true)?;
        loop {
            let before = machine.dispatches();
            let stop = memory.run(&mut machine, 1, |m, b| Ok(m.run(&program, b)?))?;
            assert_eq!(machine.dispatches() - before, 1);
            if stop != Stop::Budget {
                assert_eq!(stop, Stop::Hook(b'?'));
                assert_eq!(machine.pointer(), 0);
                break;
            }
        }
        assert_eq!(
            machine.read_cell(STATUS),
            0,
            "the store must consume DATA_BYTE"
        );
        assert_eq!(machine.read_cell(DATA_BYTE), 0xE7);
        assert_eq!(register(&machine, IP), 0x0010);
        memory.verify(&machine, &[(0, 0x41), (1, 0), (0xFFFFF, 0xE7)]);
        Ok(())
    }
}
