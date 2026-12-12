// The 5150 uses one edge-triggered 8259A in 8086 mode at ports 20h/21h.

#[derive(Default, PartialEq, Eq, Clone, serde::Serialize, serde::Deserialize)]
enum Phase {
    #[default]
    Idle,
    VectorBase,
    Mode,
    Ready,
}

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct Controller {
    phase: Phase,
    vector_base: u8,
    mask: u8,
    lines: u8,
    requests: u8,
    in_service: u8,
    acknowledging: Option<u8>,
}

impl Controller {
    pub fn write(&mut self, port: u16, value: u8) -> Result<(), &'static str> {
        match (port, &self.phase) {
            // ICW1 selects edge triggering, a single PIC and a following ICW4.
            (0x20, _) if value == 0x13 => {
                self.mask = 0;
                self.requests = 0;
                self.in_service = 0;
                self.acknowledging = None;
                self.phase = Phase::VectorBase;
            }
            // Nonspecific EOI clears the highest-priority level in service.
            (0x20, Phase::Ready) if value == 0x20 => {
                self.in_service &= self.in_service.wrapping_sub(1);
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

    pub fn set_irq(&mut self, irq: u8, high: bool) {
        let bit = 1u8 << irq;
        if high {
            self.requests |= bit & !self.lines;
            self.lines |= bit;
        } else {
            self.lines &= !bit;
        }
    }

    fn pending(&self) -> Option<u8> {
        let level = (self.requests & !self.mask).trailing_zeros();
        // The default fully nested priority resolves IRQ0 first and permits
        // only a higher-priority request to interrupt an in-service handler.
        (level < self.in_service.trailing_zeros()).then_some(level as u8)
    }

    pub fn intr(&self) -> bool {
        self.phase == Phase::Ready && self.acknowledging.is_none() && self.pending().is_some()
    }

    pub fn acknowledge_first(&mut self) -> Result<(), &'static str> {
        if self.phase != Phase::Ready || self.acknowledging.is_some() {
            return Err("unexpected first 8259A INTA cycle");
        }
        self.acknowledging = Some(match self.pending() {
            Some(level) => {
                let bit = 1 << level;
                self.requests &= !bit;
                self.in_service |= bit;
                level
            }
            // A spurious IRQ7 does not set an in-service bit.
            None => 7,
        });
        Ok(())
    }

    pub fn acknowledge_vector(&mut self) -> Result<u8, &'static str> {
        let level = self
            .acknowledging
            .take()
            .ok_or("unexpected second 8259A INTA cycle")?;
        Ok(self.vector_base | level)
    }

    pub fn in_service(&self) -> u8 {
        self.in_service
    }
}
