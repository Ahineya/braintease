// The 8237A programming interface used during IBM 5150 POST.

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Register {
    pub base: u16,
    pub current: u16,
}

impl Register {
    fn write_byte(&mut self, byte: usize, value: u8) {
        for word in [&mut self.base, &mut self.current] {
            let mut bytes = word.to_le_bytes();
            bytes[byte] = value;
            *word = u16::from_le_bytes(bytes);
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Channel {
    pub address: Register,
    pub count: Register,
    pub mode: u8,
}

pub struct Controller {
    channels: [Channel; 4],
    high_byte: bool,
    command: u8,
    mask: u8,
}

impl Default for Controller {
    fn default() -> Self {
        Self {
            channels: Default::default(),
            high_byte: false,
            command: 0,
            mask: 0x0F,
        }
    }
}

impl Controller {
    pub fn channels(&self) -> &[Channel; 4] {
        &self.channels
    }

    pub fn command(&self) -> u8 {
        self.command
    }

    pub fn mask(&self) -> u8 {
        self.mask
    }

    // The first/last flip-flop is shared across all channels and both the
    // address and count registers. Register accesses alternate low/high.
    fn next_register_byte(&mut self, port: u16) -> (&mut Register, usize) {
        let byte = usize::from(self.high_byte);
        self.high_byte = !self.high_byte;
        let channel = &mut self.channels[usize::from(port >> 1)];
        let register = if port & 1 == 0 {
            &mut channel.address
        } else {
            &mut channel.count
        };
        (register, byte)
    }

    pub fn read(&mut self, port: u16) -> Result<u8, &'static str> {
        if port > 7 {
            return Err("unsupported 8237A read port");
        }
        let (register, byte) = self.next_register_byte(port);
        Ok(register.current.to_le_bytes()[byte])
    }

    pub fn write(&mut self, port: u16, value: u8) -> Result<(), &'static str> {
        match port {
            0..=7 => {
                let (register, byte) = self.next_register_byte(port);
                register.write_byte(byte, value);
            }
            0x08 => self.command = value,
            0x0A => {
                let bit = 1 << (value & 3);
                self.mask &= !bit;
                if value & 4 != 0 {
                    self.mask |= bit;
                }
            }
            0x0B => self.channels[usize::from(value & 3)].mode = value & !3,
            0x0C => self.high_byte = false,
            0x0D => {
                // Master clear leaves the programmed address and count words.
                self.high_byte = false;
                self.command = 0;
                self.mask = 0x0F;
            }
            _ => return Err("unsupported 8237A write port"),
        }
        Ok(())
    }
}
