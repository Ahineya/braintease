//! NEC µPD765 command and seek behavior exercised by the 5150 POST.
use std::collections::VecDeque;

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    SenseInterrupt,
    Specify(u8, u8),
    Recalibrate,
    Seek(u8),
}

#[derive(Default)]
pub struct Drive {
    dor: u8,
    cylinder: u8,
    input: Vec<u8>,
    results: VecDeque<u8>,
    interrupt: Option<(u8, u8)>,
    in_motion: Option<(u32, u32, u8, u8)>,
    pub commands: Vec<Command>,
    step_clocks: u32,
}

impl Drive {
    pub fn advance(&mut self, clock: u32) {
        if let Some((started, duration, status, cylinder)) = self.in_motion {
            if clock.wrapping_sub(started) >= duration {
                self.cylinder = cylinder;
                self.interrupt = Some((status, cylinder));
                self.in_motion = None;
            }
        }
    }

    pub fn irq(&self) -> bool {
        self.dor & 8 != 0 && self.interrupt.is_some()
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
                } else if old & 4 == 0 {
                    self.in_motion = Some((clock, 64, 0xC0, self.cylinder));
                }
            }
            0x3F5 if self.dor & 4 != 0 && self.in_motion.is_none() && self.results.is_empty() => {
                self.input.push(value);
                let size = match self.input[0] {
                    0x08 => 1,
                    0x07 => 2,
                    0x03 | 0x0F => 3,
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
            _ => return Err("unsupported FDC command parameters"),
        };
        self.commands.push(command);
        Ok(())
    }

    pub fn read(&mut self, port: u16) -> Result<u8, &'static str> {
        match port {
            0x3F4 if !self.results.is_empty() => Ok(0xD0),
            0x3F4 if self.in_motion.is_some() => Ok(0x10),
            0x3F4 if !self.input.is_empty() => Ok(0x90),
            0x3F4 => Ok(0x80),
            0x3F5 => self.results.pop_front().ok_or("empty FDC result phase"),
            _ => Err("unsupported FDC read"),
        }
    }
}
