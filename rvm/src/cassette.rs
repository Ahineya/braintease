//! Ripple I's optional cassette modem. Transport time is granted in PCM samples.
//! A byte completes only after its stop bit has passed the head.
use crate::devices::{STATUS_BAD_DESCRIPTOR, STATUS_WOULD_BLOCK};
use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const COMMAND: u16 = 0x0400;
const BIT: usize = 147;
const FRAME: usize = BIT * 10;
const RATE: usize = 44100;
const NO_MEDIA: u16 = 11;
const TRANSPORT: u16 = 12;
const PROTECTED: u16 = 13;
const END: u16 = 14;
const SIGNAL: u16 = 15;
const IO: u16 = 10;

#[derive(Default, Debug, Copy, Clone, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Arm {
    #[default]
    Stop,
    Play,
    Record,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Control {
    pub op: String,
    pub path: Option<PathBuf>,
    #[serde(default)]
    pub read_only: bool,
}

#[derive(Debug)]
struct Medium {
    path: PathBuf,
    file: File,
    data: u64,
    size_field: u64,
    samples: u64,
    protected: bool,
}
impl Medium {
    fn lock(file: &File, protected: bool) -> Result<(), String> {
        #[cfg(unix)]
        {
            use std::os::fd::AsRawFd;
            let mode = if protected {
                libc::LOCK_SH
            } else {
                libc::LOCK_EX
            };
            if unsafe { libc::flock(file.as_raw_fd(), mode | libc::LOCK_NB) } != 0 {
                return Err("Cassette is already mounted".into());
            }
        }
        Ok(())
    }
    fn blank(path: &Path) -> Result<Self, String> {
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(path)
            .map_err(|e| e.to_string())?;
        Self::lock(&file, false)?;
        // Canonical empty RIFF/WAVE: PCM, one 16-bit channel, 44100 samples/s.
        let header = b"RIFF\x24\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x44\xAC\0\0\x88\x58\x01\0\x02\0\x10\0data\0\0\0\0";
        file.write_all(header).map_err(|e| e.to_string())?;
        Ok(Self {
            path: path.into(),
            file,
            data: 44,
            size_field: 40,
            samples: 0,
            protected: false,
        })
    }
    fn open(path: &Path, protected: bool) -> Result<Self, String> {
        let mut protected = protected
            || path
                .metadata()
                .map_err(|e| e.to_string())?
                .permissions()
                .readonly();
        let mut f = if protected {
            File::open(path)
        } else {
            OpenOptions::new()
                .read(true)
                .write(true)
                .open(path)
                .or_else(|_| {
                    protected = true;
                    File::open(path)
                })
        }
        .map_err(|e| e.to_string())?;
        Self::lock(&f, protected)?;
        let io = |e: std::io::Error| e.to_string();
        let mut header = [0; 12];
        f.read_exact(&mut header).map_err(io)?;
        if &header[..4] != b"RIFF" || &header[8..] != b"WAVE" {
            return Err("Expected a RIFF WAVE cassette".into());
        }
        let end = f.metadata().map_err(io)?.len();
        let mut fmt = false;
        loop {
            let mut chunk = [0; 8];
            f.read_exact(&mut chunk).map_err(io)?;
            let n = u32::from_le_bytes(chunk[4..].try_into().unwrap()) as u64;
            let start = f.stream_position().map_err(io)?;
            if start + n > end {
                return Err("Truncated WAV chunk".into());
            }
            if &chunk[..4] == b"fmt " && n >= 16 {
                let mut h = [0; 16];
                f.read_exact(&mut h).map_err(io)?;
                fmt = h[..8] == [1, 0, 1, 0, 68, 172, 0, 0] && h[12..] == [2, 0, 16, 0];
            } else if &chunk[..4] == b"data" {
                if !fmt || n % 2 != 0 {
                    return Err("Use mono 16-bit PCM at 44100 Hz".into());
                }
                // Preserve trailing metadata on imported WAVs by allowing playback only.
                return Ok(Self {
                    file: f,
                    path: path.into(),
                    data: start,
                    size_field: start - 4,
                    samples: n / 2,
                    protected: protected || start + n != end,
                });
            }
            f.seek(SeekFrom::Start(start + n + (n & 1))).map_err(io)?;
        }
    }
    fn write(&mut self, pos: u64, wave: &[i16]) -> std::io::Result<()> {
        let end = pos + wave.len() as u64;
        if self.data + end * 2 > u32::MAX as u64 {
            return Err(std::io::Error::other("Cassette full"));
        }
        self.file.seek(SeekFrom::Start(self.data + 2 * pos))?;
        let bytes: Vec<_> = wave.iter().flat_map(|x| x.to_le_bytes()).collect();
        self.file.write_all(&bytes)?;
        if end > self.samples {
            self.samples = end;
            self.file.seek(SeekFrom::Start(self.size_field))?;
            self.file.write_all(&((2 * end) as u32).to_le_bytes())?;
            self.file.seek(SeekFrom::Start(4))?;
            self.file
                .write_all(&((self.data + 2 * end - 8) as u32).to_le_bytes())?;
        }
        Ok(())
    }
    fn read(&mut self, pos: u64, count: usize) -> Result<Vec<i16>, u16> {
        if pos + count as u64 > self.samples {
            return Err(END);
        }
        self.file
            .seek(SeekFrom::Start(self.data + 2 * pos))
            .map_err(|_| IO)?;
        let mut bytes = vec![0; count * 2];
        self.file.read_exact(&mut bytes).map_err(|_| IO)?;
        Ok(bytes
            .chunks_exact(2)
            .map(|s| i16::from_le_bytes([s[0], s[1]]))
            .collect())
    }
}

#[derive(Default, Debug)]
pub struct Recorder {
    // The interactive CLI has no external PCM clock. Other hosts grant samples via tick().
    host_clock: Option<Instant>,
    medium: Option<Medium>,
    arm: Arm,
    motor: bool,
    pos: u64,
    credit: usize,
    leader: usize,
    pub waiting: bool,
    pub fast: bool,
    pub listen: bool,
    pub audio: Vec<i16>,
    error: u16,
    silence: bool,
}
impl Recorder {
    fn empty_terminal() -> Self {
        Self {
            host_clock: Some(Instant::now()),
            ..Self::default()
        }
    }

    fn terminal_recording(medium: Medium) -> Result<Self, String> {
        if medium.protected {
            return Err("Cassette is write protected".into());
        }
        Ok(Self {
            pos: medium.samples,
            medium: Some(medium),
            arm: Arm::Record,
            ..Self::empty_terminal()
        })
    }

    pub fn append_for_terminal(path: &Path) -> Result<Self, String> {
        Self::terminal_recording(Medium::open(path, false)?)
    }

    pub fn for_terminal(play: Option<&Path>, record: Option<&Path>) -> Result<Self, String> {
        if let Some(path) = play {
            Ok(Self {
                medium: Some(Medium::open(path, true)?),
                arm: Arm::Play,
                ..Self::empty_terminal()
            })
        } else if let Some(path) = record {
            Self::terminal_recording(Medium::blank(path)?)
        } else {
            Ok(Self::empty_terminal())
        }
    }
    pub fn state(&self) -> serde_json::Value {
        serde_json::json!({"name":self.medium.as_ref().and_then(|m|m.path.file_stem()?.to_str()),
            "mode":self.arm,"motor":self.motor,"position":self.pos,"length":self.medium.as_ref().map_or(0,|m|m.samples),
            "read_only":self.medium.as_ref().is_some_and(|m|m.protected),"fast":self.fast,"listen":self.listen,"error":self.error})
    }
    pub fn release(&mut self) {
        self.motor = false;
        self.credit = 0;
        self.leader = 0;
        self.silence = false;
        self.waiting = false;
    }
    pub fn control(&mut self, c: Control) -> Result<(), String> {
        match c.op.as_str() {
            "fast" | "normal" => {
                self.fast = c.op == "fast";
                self.audio.clear();
            }
            "listen" | "mute" => {
                self.listen = c.op == "listen";
                self.audio.clear();
            }
            "mount" => {
                let m = Medium::open(c.path.as_deref().ok_or("Missing WAV path")?, c.read_only)?;
                self.release();
                self.medium = Some(m);
                self.pos = 0;
                self.arm = Arm::Stop;
            }
            "eject" => {
                self.release();
                self.medium = None;
                self.pos = 0;
                self.arm = Arm::Stop;
            }
            "stop" => {
                self.release();
                self.arm = Arm::Stop;
            }
            "rewind" | "end" | "play" | "record" => {
                let m = self.medium.as_ref().ok_or("Recorder is empty")?;
                if c.op == "record" && m.protected {
                    return Err("Cassette is write protected".into());
                }
                let end = m.samples;
                self.release();
                self.arm = match c.op.as_str() {
                    "play" => Arm::Play,
                    "record" => Arm::Record,
                    "rewind" => {
                        self.pos = 0;
                        Arm::Stop
                    }
                    _ => {
                        self.pos = end;
                        Arm::Stop
                    }
                };
            }
            _ => return Err("Unknown cassette control".into()),
        }
        self.error = 0;
        Ok(())
    }
    pub fn tick(&mut self, samples: u32) {
        if self.motor {
            let elapsed = samples.min(RATE as u32) as usize * if self.fast { 32 } else { 1 };
            self.credit = (self.credit + elapsed).min(RATE * 32);
            if elapsed != 0 {
                self.waiting = false;
                if let Err(error) = self.advance_carrier() {
                    self.error = error;
                }
            }
        }
    }
    // The leader advances on the tape clock even for a program which polls
    // SENSE before offering its first octet. Park at the next start bit.
    fn advance_carrier(&mut self) -> Result<(), u16> {
        match self.arm {
            Arm::Record if self.leader > 0 => {
                let count = self.leader.min(self.credit / BIT);
                if count > 0 {
                    let wave = tone(true).repeat(count);
                    self.medium
                        .as_mut()
                        .unwrap()
                        .write(self.pos, &wave)
                        .map_err(|_| IO)?;
                    self.passed(&wave);
                    self.leader -= count;
                }
            }
            Arm::Play => {
                while self.credit >= BIT {
                    let medium = self.medium.as_mut().unwrap();
                    if self.pos >= medium.samples {
                        break;
                    }
                    let wave = medium.read(self.pos, BIT)?;
                    let bit = classify(&wave);
                    self.silence = bit.is_none();
                    if bit == Some(false) {
                        break;
                    }
                    self.passed(&wave);
                }
            }
            _ => {}
        }
        Ok(())
    }
    fn passed(&mut self, wave: &[i16]) {
        self.pos += wave.len() as u64;
        self.credit -= wave.len();
        if self.listen && !self.fast {
            self.audio.extend_from_slice(wave);
        }
    }
    fn sense(&self) -> u16 {
        let m = self.medium.as_ref();
        u16::from(m.is_some())
            | ((self.arm == Arm::Play) as u16) << 1
            | ((self.arm == Arm::Record) as u16) << 2
            | (self.motor as u16) << 3
            | (m.is_some_and(|m| m.protected) as u16) << 4
            | (m.is_some_and(|m| self.pos >= m.samples) as u16) << 5
            | ((self.motor
                && self.arm == Arm::Play
                && self.credit >= FRAME
                && m.is_some_and(|m| self.pos < m.samples)) as u16)
                << 6
            | ((self.motor && self.arm == Arm::Record && self.leader == 0 && self.credit >= FRAME)
                as u16)
                << 7
            | (1 << 8)
            | ((self.error != 0) as u16) << 9
            | (self.silence as u16) << 10
    }
    pub fn command(&mut self, op: u16, value: u16) -> Result<u16, u16> {
        if let Some(last) = self.host_clock {
            // Ten milliseconds is exactly 441 samples. Keep fractional time across polls.
            let quanta = last.elapsed().as_millis() as u64 / 10;
            if !self.motor {
                self.host_clock = Some(Instant::now());
            } else if quanta != 0 {
                self.host_clock = Some(last + Duration::from_millis(quanta * 10));
                self.tick(quanta.min(100) as u32 * 441);
            }
        }
        let result = self.operation(op, value);
        if let Err(code) = result {
            self.waiting = code == STATUS_WOULD_BLOCK;
            if self.waiting && self.host_clock.is_some() {
                std::thread::sleep(Duration::from_millis(1));
            }
            if !self.waiting {
                self.error = code;
            }
        }
        result
    }
    fn operation(&mut self, op: u16, value: u16) -> Result<u16, u16> {
        if op == 0 {
            return Ok(self.sense());
        }
        if op == 3 {
            self.release();
            return Ok(0);
        }
        let medium = self.medium.as_ref().ok_or(NO_MEDIA)?;
        if (op == 2 || op == 5) && medium.protected {
            return Err(PROTECTED);
        }
        if matches!(op, 1 | 2) {
            let arm = if op == 1 { Arm::Play } else { Arm::Record };
            if self.arm != arm {
                return Err(TRANSPORT);
            }
            if !self.motor {
                self.motor = true;
                self.leader = if op == 2 { 300 } else { 0 };
                self.error = 0;
            }
            return Ok(0);
        }
        if !self.motor {
            return Err(TRANSPORT);
        }
        match (op, self.arm) {
            (5, Arm::Record) => {
                if value > 255 {
                    return Err(STATUS_BAD_DESCRIPTOR);
                }
                if self.error == IO {
                    return Err(IO);
                }
                if self.leader > 0 || self.credit < FRAME {
                    return Err(STATUS_WOULD_BLOCK);
                }
                let mut wave = Vec::with_capacity(FRAME);
                for i in 0..10 {
                    wave.extend_from_slice(tone(i == 9 || (i > 0 && value & (1 << (i - 1)) != 0)));
                }
                self.medium
                    .as_mut()
                    .unwrap()
                    .write(self.pos, &wave)
                    .map_err(|_| IO)?;
                self.passed(&wave);
                Ok(value)
            }
            (4, Arm::Play) => {
                self.advance_carrier()?;
                if self.pos >= self.medium.as_ref().unwrap().samples {
                    return Err(END);
                }
                if self.credit < FRAME {
                    return Err(STATUS_WOULD_BLOCK);
                }
                let wave = self.medium.as_mut().unwrap().read(self.pos, FRAME)?;
                let mut byte = 0;
                for (i, w) in wave.chunks_exact(BIT).enumerate() {
                    let mark = classify(w).ok_or(SIGNAL)?;
                    if (i == 0 && mark) || (i == 9 && !mark) {
                        return Err(SIGNAL);
                    }
                    if i > 0 && i < 9 && mark {
                        byte |= 1 << (i - 1);
                    }
                }
                self.passed(&wave);
                Ok(byte)
            }
            (4 | 5, _) => Err(TRANSPORT),
            _ => Err(STATUS_BAD_DESCRIPTOR),
        }
    }
}
fn tone(mark: bool) -> &'static [i16; BIT] {
    static TABLE: std::sync::OnceLock<[[i16; BIT]; 2]> = std::sync::OnceLock::new();
    &TABLE.get_or_init(|| {
        std::array::from_fn(|b| {
            std::array::from_fn(|i| {
                (12000. * (std::f64::consts::TAU * (i as f64) * (4 << b) as f64 / BIT as f64).sin())
                    .round() as i16
            })
        })
    })[mark as usize]
}
fn classify(w: &[i16]) -> Option<bool> {
    // Matched filters for the two complete-cycle tones. Both sine and cosine
    // components keep the detection independent of carrier phase.
    let energy = |b| {
        let refwave = tone(b);
        let quarter = if b { 5 } else { 9 };
        let mut s = 0.;
        let mut c = 0.;
        for (i, x) in w.iter().enumerate() {
            s += *x as f64 * refwave[i] as f64;
            c += *x as f64 * refwave[(i + quarter) % BIT] as f64;
        }
        s * s + c * c
    };
    let a = energy(false);
    let b = energy(true);
    if a.max(b) < 1e14 || a.max(b) < 2. * a.min(b) {
        None
    } else {
        Some(b > a)
    }
}
