use super::*;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(super) struct Memory {
    bytes: Vec<u8>,
    pub(super) bus: bus::Bus,
}

impl Memory {
    pub(super) fn new(image: &[(u32, u8)]) -> Self {
        let mut memory = Self {
            bytes: vec![0; 1 << 20],
            bus: Default::default(),
        };
        for &(address, byte) in image {
            memory.write(address, byte);
        }
        memory
    }

    pub(super) fn initialize(core: Core, image: &[(u32, u8)]) -> Result<(Self, Machine)> {
        let mut machine = Machine::new(CORE_CELLS)?;
        machine.tape_mut().copy_from_slice(&core);
        Ok((Self::new(image), machine))
    }

    pub(super) fn read(&self, address: u32) -> u8 {
        self.bytes[address as usize]
    }
    pub(super) fn write(&mut self, address: u32, byte: u8) {
        self.bytes[address as usize] = byte;
    }
    pub(super) fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub(super) fn verify(&self, expected: &[(u32, u8)]) {
        for &(address, byte) in expected {
            assert_eq!(self.read(address), byte, "RAM at {address:05X}");
        }
    }

    // Process one byte emitted by BF. Only complete device requests leave
    // this adapter. No address or request fields are read from the CPU tape.
    pub(super) fn output(
        &mut self,
        byte: u8,
        observe: &mut impl FnMut(Request),
    ) -> Result<Option<(DeviceAccess, u32)>> {
        let Some(request) = self.bus.send(byte)? else {
            return Ok(None);
        };
        observe(request);
        match request {
            Request::Read(address) => self.bus.answer(&[self.read(address)]),
            Request::Write(address, value) => self.write(address, value),
            Request::Device(device, clock) => return Ok(Some((device, clock))),
        }
        Ok(None)
    }

    pub(super) fn run(
        &mut self,
        machine: &mut Machine,
        budget: u64,
        execute: impl FnMut(&mut Machine, u64) -> Result<Stop>,
    ) -> Result<BusStop> {
        self.run_observed(machine, budget, execute, |_| {})
    }

    pub(super) fn run_observed(
        &mut self,
        machine: &mut Machine,
        mut budget: u64,
        mut execute: impl FnMut(&mut Machine, u64) -> Result<Stop>,
        mut observe: impl FnMut(Request),
    ) -> Result<BusStop> {
        while budget > 0 {
            let before = machine.dispatches();
            match execute(machine, budget)? {
                Stop::Input => machine.provide_input(self.bus.receive()?)?,
                Stop::Output(byte) => {
                    if let Some((device, clock)) = self.output(byte, &mut observe)? {
                        return Ok(BusStop::Device(device, clock));
                    }
                }
                Stop::Halted if self.bus.idle() => return Ok(BusStop::Halted),
                Stop::Budget => return Ok(BusStop::Budget),
                other => {
                    return Err(
                        format!("unexpected BF stop {other:?} during bus transaction").into(),
                    )
                }
            }
            budget -= machine.dispatches() - before;
        }
        Ok(BusStop::Budget)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum BusStop {
    Halted,
    Budget,
    Device(DeviceAccess, u32),
}

impl BusStop {
    pub(super) fn device(self) -> Result<Option<(DeviceAccess, u32)>> {
        match self {
            Self::Device(access, clock) => Ok(Some((access, clock))),
            Self::Halted => Ok(None),
            Self::Budget => Err("dispatch budget exhausted".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_byte_can_straddle_a_dispatch_budget() -> Result<()> {
        let (mut memory, mut machine) = Memory::initialize([0; CORE_CELLS], &[(0x10203, 0xFF)])?;
        // Read 10203h, then store the reply at 10204h.
        let program = Program::parse(".+.+.+.,>+. .+.+ +.<.", true, false)?;
        loop {
            let before = machine.dispatches();
            let stop = memory.run(&mut machine, 1, |m, b| Ok(m.run(&program, b)?))?;
            assert!(machine.dispatches() - before <= 1);
            if stop == BusStop::Halted {
                break;
            }
            assert_eq!(stop, BusStop::Budget);
        }
        memory.verify(&[(0x10203, 0xFF), (0x10204, 0xFF)]);
        Ok(())
    }
}
