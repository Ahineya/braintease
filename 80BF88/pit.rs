// The 5150 system timer drives IRQ0 with its gate tied high.
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
enum SystemMode {
    TerminalCount,
    SquareWave,
}

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
pub struct Channel0 {
    mode: Option<SystemMode>,
    pending_low: Option<u8>,
    pending_count: Option<u32>,
    until_terminal: Option<u32>,
    period: u32,
    phase: u32,
    out: bool,
    rising: bool,
    latch: Option<u16>,
    read_high: bool,
}

impl Channel0 {
    pub fn control(&mut self, value: u8) -> Result<(), &'static str> {
        if value == 0 && matches!(self.mode, Some(SystemMode::SquareWave)) {
            if self.latch.is_none() {
                self.latch = Some(self.running_count());
            }
            return Ok(());
        }
        let mode = match value {
            0x10 => SystemMode::TerminalCount,
            0x36 => SystemMode::SquareWave,
            _ => return Err("unsupported channel 0 control word"),
        };
        let out = matches!(mode, SystemMode::SquareWave);
        *self = Self {
            mode: Some(mode),
            out,
            rising: self.rising || (out && !self.out),
            ..Self::default()
        };
        Ok(())
    }

    pub fn write_count(&mut self, value: u8) -> Result<(), &'static str> {
        match self.mode {
            Some(SystemMode::TerminalCount) => {
                let count = if value == 0 { 65_536 } else { u32::from(value) };
                self.until_terminal = Some(count + 1);
                self.out = false;
            }
            Some(SystemMode::SquareWave) => {
                if let Some(low) = self.pending_low.take() {
                    let count = u16::from_le_bytes([low, value]);
                    self.pending_count = Some(if count == 0 { 65_536 } else { u32::from(count) });
                } else {
                    self.pending_low = Some(value);
                }
            }
            None => return Err("channel 0 is not configured"),
        }
        Ok(())
    }

    pub fn advance(&mut self, mut ticks: u32) {
        if let Some(remaining) = self.until_terminal {
            if ticks >= remaining {
                self.out = true;
                self.rising = true;
                self.until_terminal = None;
            } else {
                self.until_terminal = Some(remaining - ticks);
            }
        } else if matches!(self.mode, Some(SystemMode::SquareWave)) && ticks != 0 {
            if self.period == 0 {
                let Some(count) = self.pending_count.take() else {
                    return;
                };
                self.period = count;
                ticks -= 1;
            }
            let until_wrap = self.period - self.phase;
            if ticks < until_wrap {
                self.phase += ticks;
            } else {
                self.rising = true;
                if let Some(count) = self.pending_count.take() {
                    self.period = count;
                }
                self.phase = (ticks - until_wrap) % self.period;
            }
            self.out = self.phase < self.period.div_ceil(2);
        }
    }

    fn running_count(&self) -> u16 {
        let high_ticks = self.period.div_ceil(2);
        let count = if self.phase < high_ticks {
            self.period - 2 * self.phase
        } else {
            (self.period & !1) - 2 * (self.phase - high_ticks)
        };
        count as u16
    }

    pub fn read_count(&mut self) -> Result<u8, &'static str> {
        if !matches!(self.mode, Some(SystemMode::SquareWave)) {
            return Err("unsupported timer count read");
        }
        let count = self.latch.unwrap_or_else(|| self.running_count());
        let [low, high] = count.to_le_bytes();
        if self.read_high {
            self.read_high = false;
            self.latch = None;
            Ok(high)
        } else {
            self.read_high = true;
            Ok(low)
        }
    }

    pub fn output(&self) -> bool {
        self.out
    }

    pub fn take_rising(&mut self) -> bool {
        std::mem::take(&mut self.rising)
    }
}

// The 5150 refresh timer uses 8253 channel 1 with GATE held high.
// This models its binary, low-byte-only mode 2 and count latch.

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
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
