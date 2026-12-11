// IBM 5150 8255A switch inputs and the motherboard's keyboard byte latch.
// Switch bytes use the electrical sense at the PPI pins.

const KEYBOARD_CLOCK: u8 = 0x40;
const KEYBOARD_CLEAR: u8 = 0x80;
const RESET_HOLD_CLOCKS: u32 = 59_660;
// A deterministic self-test duration for the reset-reply fixture.
pub const BAT_DELAY_CLOCKS: u32 = 95_454;
const BAT_OK: u8 = 0xAA;

pub struct SystemPorts {
    sw1: u8,
    sw2: u8,
    mode: u8,
    port_b: u8,
    clock_low_at: Option<u32>,
    reset_released_at: Option<u32>,
    keyboard_byte: Option<u8>,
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

    pub fn advance(&mut self, clock: u32) {
        if self.port_b & (KEYBOARD_CLEAR | KEYBOARD_CLOCK) == KEYBOARD_CLOCK
            && self
                .reset_released_at
                .is_some_and(|start| clock.wrapping_sub(start) >= BAT_DELAY_CLOCKS)
        {
            self.keyboard_byte = Some(BAT_OK);
            self.reset_released_at = None;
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
