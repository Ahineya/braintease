//! The bench and the touchscreen use the same machine, resident firmware and contacts.
use clap::Parser;
use ripple_asm::{AssemblerOptions, Linker, Register, RippleAssembler};
use rvm::{constants::TEXT40_BASE_WORD, input_events::InputTransition, vm::VMState, Instr, VM};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    io::{self, BufRead, Write},
    path::PathBuf,
};

const BANK: u16 = 64_000;
const MONITOR: &str = include_str!("../../examples/riplix16/monitor.asm");
const SERIAL: &str = include_str!("../../examples/riplix16/tty.asm");
const TEXT40: &str = include_str!("../../examples/riplix16/text40.asm");

#[derive(Parser)]
#[command(about = "Ripple I front panel. Prints the settled lamps as JSON.")]
struct Options {
    /// Binary digits, Enter (or ⏎), STOP, STEP, RESET, PANEL and TERMINAL.
    #[arg(long, default_value = "")]
    press: String,
    /// Stop the first call after exactly N visitor instructions.
    #[arg(long)]
    stop_after: Option<u64>,
    /// Exchange newline-delimited JSON with an interactive front end.
    #[arg(long)]
    serve: bool,
    #[arg(long)]
    text40: bool,
    #[arg(long)]
    audio: bool,
    #[arg(long)]
    disk: Option<PathBuf>,
}

#[derive(Serialize, Debug, Default)]
struct Lamps {
    bank: u16,
    offset: u16,
    cell: Option<u8>,
    contents: u16,
    code: bool,
    data: bool,
    entry: bool,
    run: bool,
    stopped: bool,
    what: bool,
}

// The command prefix needs at most four bits. Leading zeros in the operand
// are free, even when an operator holds down 0 for a very long time.
#[derive(Default)]
struct Line {
    count: u8,
    prefix: u8,
    complete: bool,
    operand: u16,
    extra: bool,
    overflow: bool,
    shift: u16,
}
impl Line {
    fn bit(&mut self, bit: u16) {
        self.shift = (self.shift << 1) | bit;
        if self.complete {
            self.extra = true;
            self.overflow |= self.operand & 0x8000 != 0;
            self.operand = (self.operand << 1) | bit;
        } else {
            self.count += 1;
            self.prefix = (self.prefix << 1) | bit as u8;
            self.complete = matches!((self.count, self.prefix), (1, 0) | (2, 2) | (4, 12..=15));
        }
    }
}

struct Firmware {
    wait: u16,
    prompt: u16,
    terminal_selected: u16,
    disarmed: u16,
    call: u16,
    enter: u16,
    ret: u16,
    resume: u16,
}
struct Machine {
    vm: VM,
    fw: Firmware,
    cell: u8,
    contents: u16,
    line: Line,
    what: bool,
    terminal: bool,
    stop_after: Option<u64>,
    fault: Option<String>,
    output: Vec<u8>,
    displayed_mode: u16,
    presentation: Option<Value>,
    interactive: bool,
}
impl Machine {
    fn new(opt: &Options) -> Result<Self, String> {
        let assembler = RippleAssembler::new(AssemblerOptions {
            bank_size: BANK,
            memory_offset: 1032,
            ..Default::default()
        });
        let source = format!("{MONITOR}\n{}", if opt.text40 { TEXT40 } else { SERIAL });
        let object = assembler.assemble(&source).map_err(|e| e.join("\n"))?;
        let image = Linker::new(BANK)
            .link(vec![object])
            .map_err(|e| e.join("\n"))?;
        let label = |name: &str| (image.labels[name].absolute_address / 4) as u16;
        let fw = Firmware {
            wait: label("read_key"),
            prompt: label("prompt"),
            terminal_selected: label("terminal_selected"),
            disarmed: label("return_disarmed"),
            call: label("call_selected"),
            enter: label("enter_visitor"),
            ret: label("visitor_return"),
            resume: label("resume_selected"),
        };
        let mut vm = VM::with_options(BANK, 4 * usize::from(BANK), opt.disk.clone());
        if !vm.disk_connected() {
            return Err("Could not attach the Ripple I disk".into());
        }
        vm.host_input_enabled = false;
        vm.mirror_stdout = false;
        vm.set_code_memory_limit(2 * usize::from(BANK))?;
        vm.load_panel_image(&image.to_binary())?;
        vm.devices.cassette = Some(Default::default());
        vm.devices.audio.set_output(opt.audio, None)?;
        let mut m = Self {
            vm,
            fw,
            cell: 0,
            contents: 0,
            line: Line::default(),
            what: false,
            terminal: false,
            stop_after: opt.stop_after,
            fault: None,
            output: vec![],
            displayed_mode: 1,
            presentation: None,
            interactive: opt.serve,
        };
        m.advance(0)?;
        m.refresh(false)?;
        Ok(m)
    }
    // Capture at the guest's flush, before it can repaint memory or BRK back
    // into the serial monitor inside the same host timeslice.
    fn capture_presentation(&mut self) {
        self.displayed_mode = self.vm.display_mode();
        self.presentation = match self.displayed_mode {
            2 => Some(json!({"text40": &self.vm.memory[TEXT40_BASE_WORD..TEXT40_BASE_WORD+1000]})),
            3 | 4 => self.vm.rgb565_display.as_ref().and_then(|d| d.snapshot()).map(|frame|
                json!({"frame":{"width":frame.width,"height":frame.height,"pixels":frame.pixels}})),
            _ => None
        };
    }
    fn at(&self, pc: u16) -> bool {
        self.vm.registers[2] == 0 && self.vm.registers[1] == pc
    }
    fn selected(&self) -> (bool, u16, u16) {
        let r = &self.vm.registers;
        (
            r[Register::S0 as usize] == 73,
            r[Register::S1 as usize],
            r[Register::S2 as usize],
        )
    }
    fn select(&mut self, code: bool, bank: u16, off: u16) {
        let r = &mut self.vm.registers;
        r[Register::S0 as usize] = if code { 73 } else { 68 };
        r[Register::S1 as usize] = bank;
        r[Register::S2 as usize] = off;
        self.cell = 0;
    }
    fn instruction(&self, bank: u16, off: u16) -> Instr {
        self.vm.instructions[usize::from(bank) * usize::from(BANK) + usize::from(off)]
    }
    fn word(i: Instr, cell: u8) -> u16 {
        [u16::from(i.opcode), i.word1, i.word2, i.word3][usize::from(cell)]
    }
    fn refresh(&mut self, explicit: bool) -> Result<(), String> {
        let (code, bank, off) = self.selected();
        self.contents = if code {
            Self::word(self.instruction(bank, off), self.cell)
        } else if !explicit && bank == 0 && off < 32 {
            0
        } else {
            self.vm.read_cell(bank, off)?
        };
        Ok(())
    }
    fn next(&mut self, wrote: bool) -> Result<(), String> {
        let (code, bank, off) = self.selected();
        if code && self.cell < 3 {
            self.cell += 1;
        } else if off + 1 < BANK {
            self.select(code, bank, off + 1);
        } else {
            self.what = !wrote;
            return Ok(());
        }
        self.refresh(false)
    }
    fn halted(&self) -> bool {
        self.fault.is_some() || matches!(self.vm.state, VMState::Halted)
    }
    fn visiting(&self) -> bool {
        self.vm.visiting_program() && !self.halted()
    }
    fn lamps(&self) -> Lamps {
        if self.terminal {
            return Lamps::default();
        }
        let run = self.visiting();
        let (code, bank, offset) = if run || self.halted() {
            (true, self.vm.registers[2], self.vm.registers[1])
        } else {
            self.selected()
        };
        let entry = self.line.count > 0;
        let contents = if entry {
            self.line.shift
        } else if run || self.halted() {
            self.vm
                .get_current_instruction()
                .map_or(0, |i| u16::from(i.opcode))
        } else {
            self.contents
        };
        Lamps {
            bank,
            offset,
            cell: code.then_some(if run || self.halted() { 0 } else { self.cell }),
            contents,
            code,
            data: !code,
            entry,
            run,
            stopped: self.vm.panel_status() != 0 && !self.halted(),
            what: self.what,
        }
    }
    // Drain firmware to the keyboard or first visitor instruction. Only the
    // latter counts towards a requested STOP; waiting for input retires nothing.
    fn advance(&mut self, mut budget: u64) -> Result<(), String> {
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(16);
        let mut firmware_steps = 0;
        let mut was_working = false;
        loop {
            self.vm.run_batch(0)?; // deliver pending BRK / STOP / STEP even with zero guest budget
            if self.halted() {
                break;
            }
            let visiting = self.vm.visiting_program();
            if !visiting
                && self.at(self.fw.wait)
                && (self.vm.input_buffer.is_empty() || !self.terminal)
            {
                if was_working {
                    self.cell = 0;
                    self.refresh(false)?;
                }
                break;
            }
            let visitor = visiting
                && !self.at(self.fw.enter)
                && !(self.vm.registers[2] == 0
                    && (self.fw.ret..self.fw.disarmed).contains(&self.vm.registers[1]));
            if visitor {
                if self.stop_after == Some(0) {
                    self.stop_after = None;
                    self.vm.request_panel_stop();
                    continue;
                }
                if budget == 0
                    || (self.interactive && budget > 1 && std::time::Instant::now() >= deadline)
                {
                    break;
                }
            } else {
                firmware_steps += 1;
                if firmware_steps > 500_000 {
                    return Err("Resident monitor did not reach its console".into());
                }
            }
            if self.vm.devices.has_pending_tick() {
                self.vm.complete_tick(Vec::new())?;
            }
            let previous = (self.vm.presented_text_pages, self.vm.presented_frames);
            let retired = self.vm.run_batch(1)?;
            if self.interactive
                && previous != (self.vm.presented_text_pages, self.vm.presented_frames)
            {
                self.capture_presentation();
            }
            if let Some(error) = self.vm.device_error.take() {
                return Err(error);
            }
            if visitor {
                budget = budget.saturating_sub(retired);
                if let Some(limit) = self.stop_after.as_mut() {
                    *limit = limit.saturating_sub(retired);
                }
            }
            // An unready modem cannot make progress until the next sample-clock grant.
            if visitor
                && budget % 256 == 0
                && self
                    .vm
                    .devices
                    .cassette
                    .as_ref()
                    .is_some_and(|r| r.lock().unwrap().waiting)
            {
                break;
            }
            was_working = true;
            if !self.vm.output_buffer.is_empty() {
                if self.terminal || visitor {
                    self.output.extend(self.vm.output_buffer.drain(..));
                    if self.vm.display_mode() <= 1 {
                        self.displayed_mode = 1;
                    }
                } else {
                    self.vm.output_buffer.clear();
                }
            }
        }
        Ok(())
    }
    fn start_firmware(&mut self, pc: u16) {
        self.vm.registers[1] = pc;
        self.vm.registers[2] = 0;
    }
    fn submit(&mut self) -> Result<(), String> {
        let line = std::mem::take(&mut self.line);
        if line.count == 0 {
            return self.next(false);
        }
        let n = line.operand;
        let (code, bank, off) = self.selected();
        if line.overflow || !line.complete {
            self.what = true;
            return Ok(());
        }
        match line.prefix {
            0 if !code || self.cell != 0 || n <= 255 => {
                if code {
                    let mut i = self.instruction(bank, off);
                    match self.cell {
                        0 => {
                            i.opcode = n as u8;
                            i.word0 = n as u8
                        }
                        1 => i.word1 = n,
                        2 => i.word2 = n,
                        _ => i.word3 = n,
                    }
                    self.vm.write_instruction(bank, off, i)?;
                } else {
                    self.vm.write_cell(bank, off, n)?;
                }
                self.contents = n;
                self.next(true)?;
            }
            2 if n < BANK => {
                self.select(code, bank, n);
                self.refresh(true)?;
            }
            12 | 13 if n < (if line.prefix == 12 { 2 } else { 4 }) => {
                self.select(line.prefix == 12, n, off);
                self.refresh(true)?;
            }
            14 if !line.extra && code => {
                self.start_firmware(self.fw.call);
                self.advance(0)?;
            }
            15 if !line.extra && self.vm.panel_status() != 0 => self.resume(false)?,
            _ => self.what = true,
        }
        Ok(())
    }
    fn resume(&mut self, step: bool) -> Result<(), String> {
        self.vm.registers[Register::A3 as usize] = if step { 6 } else { 3 };
        self.start_firmware(self.fw.resume);
        self.advance(if step { 1 } else { 0 })
    }
    fn press(&mut self, key: &str) -> Result<(), String> {
        self.what = false;
        match key {
            "PANEL" | "TERMINAL" => {
                let terminal = key == "TERMINAL";
                if self.terminal != terminal {
                    self.terminal = terminal;
                    self.cell = 0;
                    self.line = Line::default();
                    if !self.visiting() && !self.halted() {
                        self.vm.input_buffer.clear();
                        self.start_firmware(if terminal {
                            self.fw.terminal_selected
                        } else {
                            self.fw.prompt
                        });
                        self.advance(0)?;
                    }
                }
            }
            "RESET" => {
                self.line = Line::default();
                self.cell = 0;
                self.fault = None;
                self.presentation = None;
                self.displayed_mode = 1;
                self.vm.request_panel_reset();
                self.advance(0)?;
            }
            _ if self.halted() => self.what = true,
            "STOP" => {
                self.line = Line::default();
                self.vm
                    .devices
                    .cassette
                    .as_ref()
                    .unwrap()
                    .lock()
                    .unwrap()
                    .release();
                self.vm.request_panel_stop();
                self.advance(0)?;
            }
            "STEP" => {
                self.line = Line::default();
                if self.vm.panel_status() != 0 {
                    self.resume(true)?;
                } else {
                    self.what = true;
                }
            }
            "0" | "1" | "ENTER" if !self.terminal && !self.visiting() => {
                if key == "ENTER" {
                    self.submit()?;
                } else {
                    self.line.bit(u16::from(key == "1"));
                }
            }
            "0" | "1" | "ENTER" => {}
            _ => return Err(format!("Unknown panel contact: {key}")),
        }
        Ok(())
    }
    fn keys(&mut self, keys: &str, budget: u64) -> Result<(), String> {
        for token in keys.split_whitespace() {
            if token.bytes().all(|b| b == b'0' || b == b'1') {
                for ch in token.bytes() {
                    self.press(if ch == b'0' { "0" } else { "1" })?;
                }
            } else {
                self.press(
                    if token == "⏎" {
                        "ENTER".into()
                    } else {
                        token.to_ascii_uppercase()
                    }
                    .as_str(),
                )?;
            }
            if self.visiting() {
                self.advance(budget)?;
            }
        }
        Ok(())
    }
}

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct Request {
    tape: Option<rvm::cassette::Control>,
    tape_samples: u32,
    press: String,
    tty: String,
    advance: u32,
    events: Vec<InputTransition>,
}

fn transact(m: &mut Machine, request: Request) -> Result<Value, String> {
    let recorder = m.vm.devices.cassette.as_ref().unwrap().clone();
    {
        let mut deck = recorder.lock().unwrap();
        if let Some(c) = request.tape {
            deck.control(c)?;
        }
        deck.tick(request.tape_samples);
    }
    m.keys(&request.press, 4096)?;
    if (m.terminal || m.visiting()) && !m.halted() {
        m.vm.push_input_string(&request.tty);
    }
    if m.visiting() && !request.events.is_empty() {
        if !request.events.iter().all(|e| e.valid()) {
            return Err("Invalid input event".into());
        }
        if let Some(display) = &m.vm.rgb565_display {
            let state = display.get_state();
            let mut state = state.lock().map_err(|_| "Display is unavailable")?;
            for &event in &request.events {
                state.input_event(event);
            }
        }
        m.vm.devices.accept_events(request.events);
    }
    if let Err(error) = m.advance(u64::from(request.advance.min(100_000))) {
        m.fault = Some(error);
    }
    let mut reply = json!({"lamps":m.lamps(),"terminal":m.terminal,"running":m.visiting(),
        "mode":m.displayed_mode,"output":String::from_utf8_lossy(&m.output),"fault":m.fault});
    {
        let mut deck = recorder.lock().unwrap();
        reply["tape"] = deck.state();
        if !deck.audio.is_empty() {
            reply["tape_pcm"] = json!(std::mem::take(&mut deck.audio));
        }
    }
    m.output.clear();
    if let Some(Value::Object(frame)) = m.presentation.take() {
        reply.as_object_mut().unwrap().extend(frame);
    }
    Ok(reply)
}
struct ScratchDisk(PathBuf);
impl Drop for ScratchDisk {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn main() -> Result<(), String> {
    let mut opt = Options::parse();
    let _scratch = if opt.disk.is_none() {
        let id = getrandom::u64().map_err(|e| e.to_string())?;
        let path = std::env::temp_dir().join(format!("ripple-i-{id:016x}.disk"));
        std::fs::File::create_new(&path).map_err(|e| e.to_string())?;
        opt.disk = Some(path.clone());
        Some(ScratchDisk(path))
    } else {
        None
    };
    let mut machine = Machine::new(&opt)?;
    if !opt.serve {
        for contact in opt.press.split_whitespace() {
            machine.keys(contact, 4096)?;
            while machine.visiting() && machine.stop_after.is_some() {
                machine.advance(64_000)?;
            }
        }
        println!("{}", json!(machine.lamps()));
        return Ok(());
    }
    let mut stdout = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let request =
            serde_json::from_str(&line.map_err(|e| e.to_string())?).map_err(|e| e.to_string());
        let reply = request
            .and_then(|r| transact(&mut machine, r))
            .unwrap_or_else(|e| json!({"error":e}));
        writeln!(stdout, "{reply}")
            .and_then(|_| stdout.flush())
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}
