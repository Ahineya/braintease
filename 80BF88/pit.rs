// The 5150 refresh timer uses 8253 channel 1 with GATE held high.
// This models its binary, low-byte-only mode 2 and count latch.

#[derive(Default)]
pub struct Channel1 {
    configured: bool,
    reload: u32,
    pending_reload: Option<u32>,
    counter: u32,
    latched: Option<u8>,
}

impl Channel1 {
    pub fn control(&mut self, value: u8) -> Result<(), &'static str> {
        match value {
            0x54 => {
                *self = Self {
                    configured: true,
                    ..Self::default()
                };
                Ok(())
            }
            0x40 if self.configured => {
                self.latched.get_or_insert(self.counter as u8);
                Ok(())
            }
            _ => Err("unsupported channel 1 control word"),
        }
    }

    pub fn write_low(&mut self, value: u8) -> Result<(), &'static str> {
        if !self.configured {
            return Err("channel 1 is not configured for low-byte writes");
        }
        self.pending_reload = Some(if value == 0 { 65_536 } else { u32::from(value) });
        Ok(())
    }

    pub fn read_low(&mut self) -> Result<u8, &'static str> {
        if !self.configured {
            return Err("channel 1 is not configured for low-byte reads");
        }
        Ok(self.latched.take().unwrap_or(self.counter as u8))
    }

    pub fn advance(&mut self, mut ticks: u32) {
        if ticks == 0 {
            return;
        }
        if self.counter == 0 {
            let Some(reload) = self.pending_reload.take() else {
                return;
            };
            // An initial count becomes active on the next timer clock.
            self.reload = reload;
            self.counter = reload;
            ticks -= 1;
        }
        if ticks < self.counter {
            self.counter -= ticks;
            return;
        }
        ticks -= self.counter;
        // In mode 2 a new count takes effect at the next reload.
        if let Some(reload) = self.pending_reload.take() {
            self.reload = reload;
        }
        self.counter = self.reload - ticks % self.reload;
    }
}
