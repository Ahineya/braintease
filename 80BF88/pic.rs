// The 5150 uses one edge-triggered 8259A in 8086 mode at ports 20h/21h.
// This models the initialization sequence and interrupt mask register.

#[derive(Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Idle,
    VectorBase,
    Mode,
    Ready,
}

#[derive(Default)]
pub struct Controller {
    phase: Phase,
    vector_base: u8,
    mask: u8,
}

impl Controller {
    pub fn write(&mut self, port: u16, value: u8) -> Result<(), &'static str> {
        match (port, &self.phase) {
            // ICW1 selects edge triggering, a single PIC and a following ICW4.
            (0x20, _) if value == 0x13 => {
                self.mask = 0;
                self.phase = Phase::VectorBase;
            }
            (0x21, Phase::VectorBase) => {
                self.vector_base = value & 0xF8;
                self.phase = Phase::Mode;
            }
            (0x21, Phase::Mode) if value == 0x09 => self.phase = Phase::Ready,
            (0x21, Phase::Ready) => self.mask = value,
            _ => return Err("unsupported 5150 interrupt-controller write"),
        }
        Ok(())
    }

    pub fn read(&self, port: u16) -> Result<u8, &'static str> {
        match (port, &self.phase) {
            (0x21, Phase::Ready) => Ok(self.mask),
            _ => Err("unsupported 5150 interrupt-controller read"),
        }
    }

    pub fn vector_base(&self) -> Option<u8> {
        (self.phase == Phase::Ready).then_some(self.vector_base)
    }
}
