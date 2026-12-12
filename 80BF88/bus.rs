// Byte stream shared by literal BF, the optimizing interpreter and the JIT.
use super::{DeviceAccess, PortWrite, Result};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Request {
    Read(u32),
    Write(u32, u8),
    Device(DeviceAccess, u32),
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub(super) struct Bus {
    frame: [u8; 8],
    used: usize,
    reply: std::collections::VecDeque<u8>,
}

impl Bus {
    pub(super) fn send(&mut self, byte: u8) -> Result<Option<Request>> {
        if !self.reply.is_empty() {
            return Err("new bus request before consuming reply".into());
        }
        *self
            .frame
            .get_mut(self.used)
            .ok_or("invalid bus frame length")? = byte;
        self.used += 1;
        let tag = self.frame[0];
        let length = match tag {
            0 => 4,
            1 | 5..=8 => 5,
            3 => 8,
            4 => 7,
            _ => return Err(format!("unknown bus request {tag}").into()),
        };
        if self.used < length {
            return Ok(None);
        }
        self.used = 0;
        let [_, a, b, c, d, lo, hi, value] = self.frame;
        if tag <= 1 {
            if a > 15 {
                return Err("physical address exceeds 20 bits".into());
            }
            let address = u32::from_be_bytes([0, a, b, c]);
            return Ok(Some(if tag == 0 {
                Request::Read(address)
            } else {
                Request::Write(address, d)
            }));
        }
        let clock = u32::from_le_bytes([a, b, c, d]);
        let port = u16::from_le_bytes([lo, hi]);
        let device = match tag {
            3 => DeviceAccess::Write(PortWrite { port, value }),
            4 => DeviceAccess::Read(port),
            5 => DeviceAccess::SampleIntr,
            6 => DeviceAccess::AcknowledgeFirst,
            7 => DeviceAccess::AcknowledgeVector,
            8 => DeviceAccess::BusGrant,
            _ => unreachable!(),
        };
        Ok(Some(Request::Device(device, clock)))
    }

    pub(super) fn receive(&mut self) -> Result<u8> {
        self.reply
            .pop_front()
            .ok_or_else(|| "BF requested an unavailable bus reply".into())
    }

    pub(super) fn answer(&mut self, bytes: &[u8]) {
        assert!(self.reply.is_empty());
        self.reply.extend(bytes);
    }

    pub(super) fn idle(&self) -> bool {
        self.used == 0 && self.reply.is_empty()
    }
}
