// The MDA's 6845 registers and status pins. The display buffer is read
// through the motherboard's scanout view of the same Brainfuck tape RAM.
#[derive(Default)]
pub struct Display {
    index: u8,
    regs: [u8; 18],
    mode: u8,
    pub parallel_data: u8,
}

impl Display {
    pub const BASE: u32 = 0xB0000;

    pub fn write(&mut self, port: u16, value: u8) -> Result<(), &'static str> {
        match port {
            0x3B4 => self.index = value & 0x1F,
            0x3B5 => {
                if let Some(reg) = self.regs.get_mut(usize::from(self.index)) {
                    *reg = value;
                }
            }
            0x3B8 => self.mode = value,
            0x3B9 => {} // Unused on the IBM monochrome adapter.
            0x3BC => self.parallel_data = value,
            _ => return Err("unsupported MDA write"),
        }
        Ok(())
    }

    pub fn mode(&self) -> u8 {
        self.mode
    }

    pub fn status(&self, clock: u32, video_byte: impl Fn(u32) -> u8) -> u8 {
        if self.regs[0] == 0 || self.regs[4] == 0 {
            return 0;
        }
        // A nine-dot 6845 character takes about 2.64 clocks at 4.77 MHz.
        let h_total = u32::from(self.regs[0]) + 1;
        let scanlines = u32::from(self.regs[9] & 31) + 1;
        let v_total = (u32::from(self.regs[4]) + 1) * scanlines + u32::from(self.regs[5]);
        let beam = ((u64::from(clock) * 17 / 45) % u64::from(h_total * v_total)) as u32;
        let column = beam % h_total;
        let row = (beam / h_total) / scanlines;
        let sync_start = u32::from(self.regs[2]);
        let sync_width = u32::from(self.regs[3] & 15);
        let horizontal = column >= sync_start && column < sync_start + sync_width;
        let columns = u32::from(self.regs[1]);
        let visible = self.mode & 8 != 0 && column < columns && row < u32::from(self.regs[6]);
        // POST scans reverse-video space characters. For a space the video
        // level comes from the attribute's background, without a font ROM.
        let video = visible
            && video_byte(Self::BASE + (2 * (row * columns + column) + 1) % 4096) & 0x70 != 0;
        u8::from(horizontal) | (u8::from(video) << 3)
    }
}
