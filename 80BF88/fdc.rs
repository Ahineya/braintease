//! NEC µPD765 seek and read behavior for the original 5150 diskette drive.
use super::dma;
use std::collections::VecDeque;

#[derive(Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Command {
    SenseInterrupt,
    Specify(u8, u8),
    Recalibrate,
    Seek(u8),
    ReadData { cylinder: u8, sector: u8 },
}

pub const SECTOR_BYTES: usize = 512;
const SECTORS: u8 = 8;
const CYLINDERS: u8 = 40;
// At 250 kbit/s on a 4.77 MHz machine, a byte arrives every ~153 clocks.
const BYTE_CLOCKS: u32 = 153;

#[derive(serde::Serialize, serde::Deserialize)]
struct ReadData {
    clock: u32,
    cylinder: u8,
    sector: u8,
    end_sector: u8,
    byte: usize,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Drive {
    dor: u8,
    cylinder: u8,
    input: Vec<u8>,
    results: VecDeque<u8>,
    interrupt: Option<(u8, u8)>,
    in_motion: Option<(u32, u32, u8, u8)>,
    pub commands: Vec<Command>,
    step_clocks: u32,
    #[serde(skip)] // Reattach the selected diskette at the bootstrap boundary.
    media: Option<Vec<u8>>,
    reading: Option<ReadData>,
    read_interrupt: bool,
}

impl Drive {
    pub fn mount(&mut self, media: Vec<u8>) -> Result<(), &'static str> {
        if media.len() != usize::from(CYLINDERS) * usize::from(SECTORS) * SECTOR_BYTES {
            return Err("expected a raw 160 KiB disk image");
        }
        self.media = Some(media);
        Ok(())
    }

    pub fn advance_seek(&mut self, clock: u32) {
        if let Some((started, duration, status, cylinder)) = self.in_motion {
            if clock.wrapping_sub(started) >= duration {
                self.cylinder = cylinder;
                self.interrupt = Some((status, cylinder));
                self.in_motion = None;
            }
        }
    }

    pub fn dma_active(&self) -> bool {
        self.reading.is_some()
    }

    pub fn grant_dma(
        &mut self,
        clock: u32,
        dma: &mut dma::Controller,
        mut write_ram: impl FnMut(u32, u8),
    ) -> bool {
        let Some(mut read) = self.reading.take() else {
            return false;
        };
        if clock.wrapping_sub(read.clock) < BYTE_CLOCKS {
            self.reading = Some(read);
            return false;
        }
        let Some((address, terminal)) = dma.diskette_write() else {
            self.read_result(0x40, 0x10, read.cylinder, read.sector);
            return false;
        };
        let sector_index =
            usize::from(read.cylinder) * usize::from(SECTORS) + usize::from(read.sector - 1);
        let byte = self.media.as_ref().unwrap()[sector_index * SECTOR_BYTES + read.byte];
        write_ram(address, byte);
        read.clock = read.clock.wrapping_add(BYTE_CLOCKS);
        read.byte += 1;
        let end_of_sector = read.byte == SECTOR_BYTES;
        if terminal {
            let (cylinder, sector) = if end_of_sector && read.sector == read.end_sector {
                (read.cylinder + 1, 1)
            } else {
                (read.cylinder, read.sector + 1)
            };
            self.read_result(0, 0, cylinder, sector);
            return true;
        }
        if end_of_sector {
            if read.sector == read.end_sector {
                self.read_result(0x40, 0x80, read.cylinder, read.sector);
                return true;
            }
            read.sector += 1;
            read.byte = 0;
        }
        self.reading = Some(read);
        true
    }

    fn read_result(&mut self, st0: u8, st1: u8, cylinder: u8, sector: u8) {
        self.results.extend([st0, st1, 0, cylinder, 0, sector, 2]);
        self.read_interrupt = true;
    }

    pub fn irq(&self) -> bool {
        self.dor & 8 != 0 && (self.interrupt.is_some() || self.read_interrupt)
    }

    pub fn motor(&self) -> bool {
        self.dor & 0x10 != 0
    }

    pub fn write(&mut self, port: u16, value: u8, clock: u32) -> Result<(), &'static str> {
        match port {
            0x3F2 => {
                let old = self.dor;
                self.dor = value;
                if value & 4 == 0 {
                    self.input.clear();
                    self.results.clear();
                    self.interrupt = None;
                    self.in_motion = None;
                    self.reading = None;
                    self.read_interrupt = false;
                } else if old & 4 == 0 {
                    self.in_motion = Some((clock, 64, 0xC0, self.cylinder));
                }
            }
            0x3F5
                if self.dor & 4 != 0
                    && self.in_motion.is_none()
                    && self.reading.is_none()
                    && self.results.is_empty() =>
            {
                self.input.push(value);
                let size = match self.input[0] {
                    0x08 => 1,
                    0x07 => 2,
                    0x03 | 0x0F => 3,
                    0x66 | 0xE6 | 0x46 | 0xC6 => 9,
                    _ => return Err("unsupported FDC command"),
                };
                if self.input.len() == size {
                    self.finish_command(clock)?;
                    self.input.clear();
                }
            }
            _ => return Err("unexpected FDC write"),
        }
        Ok(())
    }

    fn finish_command(&mut self, clock: u32) -> Result<(), &'static str> {
        let command = match self.input.as_slice() {
            [0x08] => {
                let (status, cylinder) = self.interrupt.take().unwrap_or((0x80, self.cylinder));
                self.results.push_back(status);
                if status != 0x80 {
                    self.results.push_back(cylinder);
                }
                Command::SenseInterrupt
            }
            [0x03, step, load] => {
                // At the PC's 250 kbit/s data rate the step interval is
                // 2 ms times (16 - SRT), expressed in 4.77 MHz CPU clocks.
                self.step_clocks = (16 - u32::from(step >> 4)) * 9_546;
                Command::Specify(*step, *load)
            }
            [0x07, 0] if self.motor() => {
                self.in_motion = Some((
                    clock,
                    self.step_clocks.max(9_546) * u32::from(self.cylinder.max(1)),
                    0x20,
                    0,
                ));
                Command::Recalibrate
            }
            [0x0F, 0, cylinder] if self.motor() => {
                let steps = self.cylinder.abs_diff(*cylinder).max(1);
                self.in_motion = Some((
                    clock,
                    self.step_clocks.max(9_546) * u32::from(steps),
                    0x20,
                    *cylinder,
                ));
                Command::Seek(*cylinder)
            }
            [0x66 | 0xE6 | 0x46 | 0xC6, 0, cylinder, 0, sector, 2, end, _, _] => {
                let (cylinder, sector, end) = (*cylinder, *sector, *end);
                if self.media.is_some()
                    && self.motor()
                    && self.dor & 0x0B == 8
                    && cylinder == self.cylinder
                    && cylinder < CYLINDERS
                    && (1..=end).contains(&sector)
                    && end <= SECTORS
                {
                    self.reading = Some(ReadData {
                        clock,
                        cylinder,
                        sector,
                        end_sector: end,
                        byte: 0,
                    });
                } else {
                    self.read_result(0x40, 0x04, cylinder, sector);
                }
                Command::ReadData { cylinder, sector }
            }
            _ => return Err("unsupported FDC command parameters"),
        };
        self.commands.push(command);
        Ok(())
    }

    pub fn read(&mut self, port: u16) -> Result<u8, &'static str> {
        match port {
            0x3F4 if !self.results.is_empty() => Ok(0xD0),
            0x3F4 if self.in_motion.is_some() || self.reading.is_some() => Ok(0x10),
            0x3F4 if !self.input.is_empty() => Ok(0x90),
            0x3F4 => Ok(0x80),
            0x3F5 => {
                self.read_interrupt = false;
                self.results.pop_front().ok_or("empty FDC result phase")
            }
            _ => Err("unsupported FDC read"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_across_sectors_and_dma_address_wrap() {
        let bytes = usize::from(CYLINDERS) * usize::from(SECTORS) * SECTOR_BYTES;
        let mut media = vec![0; bytes];
        media[6 * SECTOR_BYTES..7 * SECTOR_BYTES].fill(0x67);
        media[7 * SECTOR_BYTES..8 * SECTOR_BYTES].fill(0x78);
        let mut drive = Drive::default();
        drive.mount(media).unwrap();
        let mut dma = dma::Controller::default();
        dma.write(0x0B, 0x46).unwrap();
        dma.write(0x81, 0x03).unwrap();
        for byte in [0x00, 0xFF] {
            dma.write(4, byte).unwrap();
        }
        for byte in [0xFF, 0x03] {
            dma.write(5, byte).unwrap();
        }
        dma.write(0x0A, 2).unwrap();
        drive.write(0x3F2, 0x1C, 0).unwrap();
        drive.advance_seek(64);
        drive.write(0x3F5, 8, 64).unwrap();
        assert_eq!(drive.read(0x3F5), Ok(0xC0));
        assert_eq!(drive.read(0x3F5), Ok(0));
        for byte in [0x66, 0, 0, 0, 7, 2, 8, 0x2A, 0xFF] {
            drive.write(0x3F5, byte, 64).unwrap();
        }
        let mut written = Vec::new();
        let transfer_clocks = BYTE_CLOCKS * (2 * SECTOR_BYTES) as u32;
        while drive.grant_dma(64 + transfer_clocks - 1, &mut dma, |addr, value| {
            written.push((addr, value))
        }) {}
        assert_eq!(written.len(), 2 * SECTOR_BYTES - 1);
        assert!(!drive.irq());
        assert!(
            drive.grant_dma(64 + transfer_clocks, &mut dma, |addr, value| written
                .push((addr, value)))
        );
        assert!(drive.irq());
        assert_eq!(drive.read(0x3F4), Ok(0xD0));
        assert_eq!(drive.read(0x3F5), Ok(0));
        assert!(!drive.irq());
        assert_eq!(
            (0..6)
                .map(|_| drive.read(0x3F5).unwrap())
                .collect::<Vec<_>>(),
            [0, 0, 1, 0, 1, 2],
        );
        assert_eq!(dma.read(8), Ok(4));
        assert_eq!(dma.read(8), Ok(0));
        assert_eq!(dma.channels()[2].count.current, 0xFFFF);
        let expected: Vec<_> = (0..2 * SECTOR_BYTES)
            .map(|offset| {
                let address = 0x30000 | u32::from(0xFF00u16.wrapping_add(offset as u16));
                (address, if offset < SECTOR_BYTES { 0x67 } else { 0x78 })
            })
            .collect();
        assert_eq!(written, expected);
    }
}
