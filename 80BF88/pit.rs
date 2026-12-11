// The 5150 system timer drives IRQ0. Its POST configures binary mode 0,
// with GATE held high and only the low byte of the count written.
#[derive(Default)]
pub struct Channel0 {
    configured: bool,
    until_terminal: Option<u32>,
    out: bool,
}

impl Channel0 {
    pub fn control(&mut self, value: u8) -> Result<(), &'static str> {
        if value != 0x10 {
            return Err("unsupported channel 0 control word");
        }
        *self = Self {
            configured: true,
            ..Self::default()
        };
        Ok(())
    }

    pub fn write_low(&mut self, value: u8) -> Result<(), &'static str> {
        if !self.configured {
            return Err("channel 0 is not configured for low-byte writes");
        }
        let count = if value == 0 { 65_536 } else { u32::from(value) };
        // The first PIT tick loads the counter. It then takes count ticks
        // to reach zero and raise OUT until the next write.
        self.until_terminal = Some(count + 1);
        self.out = false;
        Ok(())
    }

    pub fn advance(&mut self, ticks: u32) {
        if let Some(remaining) = self.until_terminal {
            if ticks >= remaining {
                self.out = true;
                self.until_terminal = None;
            } else {
                self.until_terminal = Some(remaining - ticks);
            }
        }
    }

    pub fn output(&self) -> bool {
        self.out
    }
}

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
