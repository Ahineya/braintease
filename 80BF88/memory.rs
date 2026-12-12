use super::*;

// Memory bus ABI in 8088.bfm. The hook at A19 strobes one byte transfer.
// The BF CPU drives A0..A19. The motherboard samples their binary levels.
const DATA_BYTE: usize = 2;
const A0: usize = CORE_HEADER + 4; // L_ADDRESS, row zero
const ADDRESS_BITS: usize = 20;
const MEMORY_STROBE: usize = A0 + (ADDRESS_BITS - 1) * STRIDE;

pub(super) fn sample_address(machine: &Machine) -> Result<usize> {
    let mut address = 0;
    for bit in 0..ADDRESS_BITS {
        let level = machine.read_cell(A0 + bit * STRIDE);
        if level > 1 {
            return Err(format!("non-binary address line A{bit}: {level}").into());
        }
        address |= usize::from(level) << bit;
    }
    Ok(address)
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) enum Memory {
    Tape,
    Host(Vec<u8>),
}

impl Memory {
    pub(super) fn tape_cells(host: bool) -> usize {
        if host {
            RAM_BASE
        } else {
            // Speculative reads can reach an unseeded byte anywhere on the bus.
            RAM_BASE + (1 << 20) * RAM_STRIDE
        }
    }

    pub(super) fn initialize(host: bool, core: Core, image: &Ram) -> Result<(Self, Machine)> {
        let mut machine = Machine::new(Self::tape_cells(host))?;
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
            if pointer != MEMORY_STROBE {
                return Err(format!("unexpected memory strobe at cell {pointer}").into());
            }
            let address = sample_address(machine)?;
            if stop == Stop::Hook(b'?') {
                machine.write_cell(DATA_BYTE, u16::from(bytes[address]));
            } else {
                bytes[address] = u8::try_from(machine.read_cell(DATA_BYTE))?;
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
    fn motherboard_samples_only_the_driven_bus_and_respects_the_budget() -> Result<()> {
        let mut core = [0; RAM_BASE];
        drive_bits(&mut core, CS, 0xFFFF);
        drive_bits(&mut core, IP, 0x0010); // CS:IP points to zero.
        let address = 0xABCDF;
        for bit in 0..ADDRESS_BITS {
            core[A0 + bit * STRIDE] = ((address >> bit) & 1) as u16;
        }
        let (mut memory, mut machine) = Memory::initialize(true, core, &[])?;
        memory.write(&mut machine, address, 0x40); // A DMA write.
        let to_bus = ">".repeat(MEMORY_STROBE);
        let to_data = "<".repeat(MEMORY_STROBE - DATA_BYTE);
        let back_to_bus = ">".repeat(MEMORY_STROBE - DATA_BYTE);
        let to_board = "<".repeat(MEMORY_STROBE);
        let program = Program::parse(
            &format!("{to_bus}?{to_data}+{back_to_bus}!{to_board}?"),
            true,
            true,
        )?;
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
        assert_eq!(machine.read_cell(DATA_BYTE), 0x41);
        memory.verify(&machine, &[(0, 0), (address, 0x41), (address + 1, 0)]);
        Ok(())
    }
}
