use std::collections::VecDeque;

// IBM 5150 8255A switch inputs and the motherboard's keyboard byte latch.
// Switch bytes use the electrical sense at the PPI pins.

const KEYBOARD_CLOCK: u8 = 0x40;
const KEYBOARD_CLEAR: u8 = 0x80;
const RESET_HOLD_CLOCKS: u32 = 59_660;
// A deterministic self-test duration for the reset-reply fixture.
pub const BAT_DELAY_CLOCKS: u32 = 95_454;
const BAT_OK: u8 = 0xAA;
// Enough clocks for one XT serial byte and an idle interval.
const KEYBOARD_BYTE_CLOCKS: u32 = 5_000;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct SystemPorts {
    sw1: u8,
    sw2: u8,
    mode: u8,
    port_b: u8,
    clock_low_at: Option<u32>,
    reset_released_at: Option<u32>,
    keyboard_byte: Option<u8>,
    pending_keys: VecDeque<u8>,
    last_key_clock: u32,
}

impl SystemPorts {
    pub fn new(sw1: u8, sw2: u8) -> Self {
        Self {
            sw1,
            sw2,
            mode: 0x9B,
            port_b: 0,
            clock_low_at: None,
            reset_released_at: None,
            keyboard_byte: None,
            pending_keys: VecDeque::new(),
            last_key_clock: 0,
        }
    }

    pub fn write(&mut self, port: u16, value: u8, clock: u32) -> Result<(), &'static str> {
        match port {
            0x63 if value & 0xE4 == 0x80 => {
                self.mode = value;
                self.write_port_b(0, clock);
                Ok(())
            }
            0x61 if self.mode & 0x02 == 0 => {
                self.write_port_b(value, clock);
                Ok(())
            }
            _ => Err("unsupported 5150 PPI write"),
        }
    }

    fn write_port_b(&mut self, value: u8, clock: u32) {
        let old = self.port_b;
        self.port_b = value;
        if value & KEYBOARD_CLEAR != 0 {
            self.keyboard_byte = None;
        }
        if old & KEYBOARD_CLOCK != 0 && value & KEYBOARD_CLOCK == 0 {
            self.clock_low_at = Some(clock);
            self.reset_released_at = None;
        } else if old & KEYBOARD_CLOCK == 0 && value & KEYBOARD_CLOCK != 0 {
            if let Some(start) = self.clock_low_at.take() {
                if clock.wrapping_sub(start) >= RESET_HOLD_CLOCKS {
                    self.reset_released_at = Some(clock);
                }
            }
        }
    }

    pub fn queue_key(&mut self, scan_code: u8) {
        self.queue_chord(scan_code, &[]);
    }

    pub fn queue_chord(&mut self, scan_code: u8, modifiers: &[u8]) {
        self.pending_keys.extend(modifiers);
        self.pending_keys.extend([scan_code, scan_code | 0x80]);
        self.pending_keys
            .extend(modifiers.iter().rev().map(|code| code | 0x80));
    }

    pub fn keyboard_pending(&self) -> bool {
        !self.pending_keys.is_empty() || self.keyboard_byte.is_some()
    }

    pub fn advance(&mut self, clock: u32) {
        if self.port_b & (KEYBOARD_CLEAR | KEYBOARD_CLOCK) != KEYBOARD_CLOCK
            || self.keyboard_byte.is_some()
        {
            return;
        }
        if let Some(start) = self.reset_released_at {
            if clock.wrapping_sub(start) >= BAT_DELAY_CLOCKS {
                self.keyboard_byte = Some(BAT_OK);
                self.reset_released_at = None;
                self.last_key_clock = clock;
            }
        } else if clock.wrapping_sub(self.last_key_clock) >= KEYBOARD_BYTE_CLOCKS {
            self.keyboard_byte = self.pending_keys.pop_front();
            if self.keyboard_byte.is_some() {
                self.last_key_clock = clock;
            }
        }
    }

    pub fn port_b(&self) -> u8 {
        self.port_b
    }

    pub fn keyboard_irq(&self) -> bool {
        self.keyboard_byte.is_some()
    }

    pub fn read(&self, port: u16) -> Result<u8, &'static str> {
        match port {
            // PB7 clears the latch and selects the SW1 sense lines.
            0x60 if self.mode & 0x10 != 0 && self.port_b & KEYBOARD_CLEAR != 0 => Ok(self.sw1),
            0x60 if self.mode & 0x10 != 0 => Ok(self.keyboard_byte.unwrap_or(0)),
            0x61 if self.mode & 0x02 == 0 => Ok(self.port_b),
            // PB2 selects SW2's expansion-memory nibble or its spare switch.
            // The upper input pins are idle in this model.
            0x62 if self.mode & 0x09 == 0x09 => Ok(if self.port_b & 0x04 != 0 {
                self.sw2 & 0x0F
            } else {
                (self.sw2 >> 4) & 1
            }),
            _ => Err("unsupported 5150 PPI read"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queued_keys_wait_for_clock_and_clear_between_bytes() {
        let mut ports = SystemPorts::new(0x35, 0);
        ports.write(0x63, 0x99, 0).unwrap();
        ports.queue_key(0x20);
        ports.advance(KEYBOARD_BYTE_CLOCKS);
        assert!(!ports.keyboard_irq());
        ports.write(0x61, KEYBOARD_CLOCK, 0).unwrap();
        ports.advance(KEYBOARD_BYTE_CLOCKS - 1);
        assert!(!ports.keyboard_irq());
        ports.advance(KEYBOARD_BYTE_CLOCKS);
        assert_eq!(ports.read(0x60), Ok(0x20));
        ports.advance(KEYBOARD_BYTE_CLOCKS * 2);
        assert_eq!(ports.read(0x60), Ok(0x20));
        ports
            .write(
                0x61,
                KEYBOARD_CLOCK | KEYBOARD_CLEAR,
                KEYBOARD_BYTE_CLOCKS * 2,
            )
            .unwrap();
        assert!(!ports.keyboard_irq());
        ports.advance(KEYBOARD_BYTE_CLOCKS * 2);
        assert!(!ports.keyboard_irq());
        ports
            .write(0x61, KEYBOARD_CLOCK, KEYBOARD_BYTE_CLOCKS * 2)
            .unwrap();
        ports.advance(KEYBOARD_BYTE_CLOCKS * 2);
        assert_eq!(ports.read(0x60), Ok(0xA0));
        ports
            .write(
                0x61,
                KEYBOARD_CLOCK | KEYBOARD_CLEAR,
                KEYBOARD_BYTE_CLOCKS * 2,
            )
            .unwrap();
        assert!(!ports.keyboard_pending());
    }
}
