// 8237A registers and the 5150 diskette DMA channel.

#[derive(Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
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

#[derive(Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Channel {
    pub address: Register,
    pub count: Register,
    pub mode: u8,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Controller {
    channels: [Channel; 4],
    high_byte: bool,
    command: u8,
    mask: u8,
    terminal_count: u8,
    pages: [u8; 4],
}

impl Default for Controller {
    fn default() -> Self {
        Self {
            channels: Default::default(),
            high_byte: false,
            command: 0,
            mask: 0x0F,
            terminal_count: 0,
            pages: [0; 4],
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
        if port == 0x08 {
            return Ok(std::mem::take(&mut self.terminal_count));
        }
        if port > 7 {
            return Err("unsupported 8237A read port");
        }
        let (register, byte) = self.next_register_byte(port);
        Ok(register.current.to_le_bytes()[byte])
    }

    // One diskette DACK in single, device-to-memory mode.
    // Only the address word wraps. The external page register does not carry.
    pub fn diskette_write(&mut self) -> Option<(u32, bool)> {
        const CHANNEL: usize = 2;
        let channel = &mut self.channels[CHANNEL];
        if self.mask & (1 << CHANNEL) != 0 || self.command & 4 != 0 || channel.mode != 0x44 {
            return None;
        }
        let address = (u32::from(self.pages[CHANNEL]) << 16) | u32::from(channel.address.current);
        let terminal = channel.count.current == 0;
        channel.address.current = channel.address.current.wrapping_add(1);
        channel.count.current = channel.count.current.wrapping_sub(1);
        if terminal {
            self.terminal_count |= 1 << CHANNEL;
            self.mask |= 1 << CHANNEL;
        }
        Some((address, terminal))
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
                self.terminal_count = 0;
            }
            0x81 => self.pages[2] = value & 0x0F,
            0x82 => self.pages[3] = value & 0x0F,
            0x83 => self.pages[0] = value & 0x0F,
            _ => return Err("unsupported 8237A write port"),
        }
        Ok(())
    }
}
