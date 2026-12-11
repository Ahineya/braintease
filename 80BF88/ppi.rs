// Configuration-switch input through the IBM 5150's 8255A in mode 0.
// Switch bytes use the electrical sense at the PPI pins.

pub struct SwitchPorts {
    sw1: u8,
    sw2: u8,
    mode: u8,
    port_b: u8,
}

impl SwitchPorts {
    pub fn new(sw1: u8, sw2: u8) -> Self {
        Self {
            sw1,
            sw2,
            mode: 0x9B,
            port_b: 0,
        }
    }

    pub fn write(&mut self, port: u16, value: u8) -> Result<(), &'static str> {
        match port {
            0x63 if value & 0xE4 == 0x80 => {
                self.mode = value;
                self.port_b = 0;
                Ok(())
            }
            0x61 if self.mode & 0x02 == 0 => {
                self.port_b = value;
                Ok(())
            }
            _ => Err("unsupported 5150 switch-port write"),
        }
    }

    pub fn read(&self, port: u16) -> Result<u8, &'static str> {
        match port {
            // PB7 selects the SW1 sense lines in place of the keyboard latch.
            0x60 if self.mode & 0x10 != 0 && self.port_b & 0x80 != 0 => Ok(self.sw1),
            // PB2 selects SW2's expansion-memory nibble or its spare switch.
            // The upper input pins are idle in this switch-port model.
            0x62 if self.mode & 0x09 == 0x09 => Ok(if self.port_b & 0x04 != 0 {
                self.sw2 & 0x0F
            } else {
                (self.sw2 >> 4) & 1
            }),
            _ => Err("unsupported 5150 switch-port read"),
        }
    }
}
