//! Front-panel signals for the Riplix16 monitor image (ABI 1).
//! MMIO 11 belongs to this machine profile only. Switch CPU contexts only
//! between instructions, including when a keystroke arrives during an MMIO read.
use super::{interrupts::IrqController, Instr, VMState, VM};
use crate::{constants::DATA_SECTION_OFFSET, mmu::Mmu};
use ripple_asm::Register;
#[cfg(not(target_arch = "wasm32"))]
use std::io::IsTerminal;

const STOP_VECTOR: u16 = 1;
const WARM_VECTOR: u16 = 2;

#[derive(Clone, Copy)]
enum Signal {
    Stop,
    Break { bank: u16, pc: u16 },
    Continue,
    Step,
    StopAfterInstruction(u64),
    Reset,
}

struct Suspended {
    irq: IrqController,
    mmu: Mmu,
    stopped_at: u64,
    display_mode: u16,
    display_enabled: bool,
    reason: u16,
}

pub(super) struct Panel {
    code: Vec<Instr>,
    data: Vec<u16>,
    signal: Option<Signal>,
    suspended: Option<Suspended>,
    visiting: bool,
    quit: bool,
    faulted: bool,
}

impl VM {
    pub(super) fn install_panel(
        &mut self,
        entry: u32,
        offset: usize,
        size: usize,
    ) -> Result<(), String> {
        let bank = usize::from(self.bank_size);
        // ABI 1 also shipped with 4,096-address banks in the first monitor.
        if !matches!(bank, 4096 | 64_000)
            || self.memory.len() < bank * 4
            || self.code_memory_capacity() < bank * 2
            || !(3..=bank).contains(&self.instructions.len())
            || self.instructions[..3].iter().any(|i| {
                i.opcode != 0x13
                    || i.word1 != 0
                    || i.word2 != 0
                    || usize::from(i.word3) >= self.instructions.len()
            })
            || entry != 0
            || offset != DATA_SECTION_OFFSET
            || offset + size > bank
            || size < 4
            || self.memory[offset..offset + 4] != [82, 49, 54, 1]
        {
            return Err("Ripple I front panel needs an ABI 1 monitor, two instruction banks and four data banks".into());
        }
        self.panel = Some(Box::new(Panel {
            code: self.instructions.clone(),
            data: self.memory[offset..offset + size].to_vec(),
            signal: None,
            suspended: None,
            visiting: false,
            quit: false,
            faulted: false,
        }));
        Ok(())
    }

    pub fn visiting_program(&self) -> bool {
        self.panel.as_ref().is_some_and(|panel| panel.visiting)
    }

    pub fn request_panel_stop(&mut self) {
        if let Some(p) = self.panel.as_mut() {
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(deck) = &self.devices.cassette {
                deck.lock().unwrap().release();
            }
            if p.visiting && p.signal.is_none() {
                p.signal = Some(Signal::Stop);
            }
        }
    }

    pub fn request_panel_reset(&mut self) {
        if let Some(p) = self.panel.as_mut() {
            p.signal = Some(Signal::Reset);
        }
    }

    pub(super) fn queue_panel_break(&mut self) -> bool {
        if let Some(p) = self.panel.as_mut() {
            if p.visiting {
                if !matches!(
                    p.signal,
                    Some(Signal::Reset | Signal::StopAfterInstruction(_))
                ) {
                    p.signal = Some(Signal::Break {
                        bank: self.registers[Register::Pcb as usize],
                        pc: self.registers[Register::Pc as usize],
                    });
                }
                return true;
            }
        }
        false
    }

    /// Host view of the suspension reason exposed to the monitor at D 0:000B.
    pub fn panel_status(&self) -> u16 {
        self.panel
            .as_ref()
            .and_then(|p| p.suspended.as_ref())
            .map_or(0, |s| s.reason)
    }

    pub(super) fn panel_command(&mut self, command: u16) {
        let p = self.panel.as_mut().unwrap();
        if matches!(p.signal, Some(Signal::Reset)) {
            return;
        }
        match command {
            1 => {
                p.suspended = None;
                p.visiting = true;
            }
            2 => p.visiting = false,
            3 if p.suspended.is_some() => p.signal = Some(Signal::Continue),
            4 => p.signal = Some(Signal::Reset),
            5 => p.quit = true,
            6 if p.suspended.is_some() => p.signal = Some(Signal::Step),
            _ => {}
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn panel_faulted(&self) -> bool {
        self.panel.as_ref().is_some_and(|p| p.faulted)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn hold_panel_fault(&mut self, error: &str) -> bool {
        if let Some(p) = self.panel.as_mut() {
            if self.host_input_enabled && !p.quit && std::io::stdin().is_terminal() {
                eprintln!("\r\nRipple I stopped ({error}). F6 resets the machine; Ctrl+C exits.");
                p.faulted = true;
                return true;
            }
        }
        false
    }

    /// Returns true when the next dispatch has a one-instruction budget.
    pub(crate) fn service_panel(&mut self) -> Result<bool, String> {
        let Some(signal) = self.panel.as_mut().and_then(|p| p.signal.take()) else {
            return Ok(false);
        };
        let monitor_ram = 3 * usize::from(self.bank_size);
        let debug_ram = monitor_ram + 0x100;
        let p = self.panel.as_mut().unwrap();
        match signal {
            Signal::Stop | Signal::Break { .. } | Signal::StopAfterInstruction(_) => {
                if !p.visiting || !matches!(self.state, VMState::Running) {
                    return Ok(false);
                }
                if let Signal::StopAfterInstruction(start) = signal {
                    if self.executed_instructions == start {
                        // Zero budget and a pending device tick can both defer execution.
                        p.signal = Some(signal);
                        return Ok(true);
                    }
                }
                let pc = self.registers[Register::Pc as usize];
                let bank = self.registers[Register::Pcb as usize];
                let (reason, site, site_bank) = match signal {
                    Signal::Break { pc, bank } => (2, pc, bank),
                    Signal::StopAfterInstruction(_) => (3, pc, bank),
                    _ => (1, pc, bank),
                };
                // Registers hold the continuation. A software BRK has already
                // retired, so its site and continuation can even be in different banks.
                self.memory[debug_ram..debug_ram + 32].copy_from_slice(&self.registers);
                self.memory[debug_ram + 32] = site;
                self.memory[debug_ram + 33] = site_bank;
                p.suspended = Some(Suspended {
                    irq: std::mem::take(&mut self.irq),
                    mmu: std::mem::take(&mut self.mmu),
                    stopped_at: self.executed_instructions,
                    display_mode: self.display_mode,
                    display_enabled: self.display_enabled,
                    reason,
                });
                p.visiting = false;
                self.registers = [0; 32];
                self.registers[Register::Pc as usize] = STOP_VECTOR;
                self.sync_irq_memory();
                self.jit_flush_mappings();
            }
            Signal::Continue | Signal::Step => {
                let Some(s) = p.suspended.take() else {
                    return Ok(false);
                };
                self.irq = s.irq;
                if let Some(deadline) = self.irq.timer_deadline.as_mut() {
                    *deadline = deadline.saturating_add(self.executed_instructions - s.stopped_at);
                }
                self.mmu = s.mmu;
                self.registers
                    .copy_from_slice(&self.memory[debug_ram..debug_ram + 32]);
                self.registers[0] = 0;
                p.visiting = true;
                if matches!(signal, Signal::Step) {
                    p.signal = Some(Signal::StopAfterInstruction(self.executed_instructions));
                }
                self.sync_irq_memory();
                self.jit_flush_mappings();
                if self.display_mode != s.display_mode {
                    self.handle_display_mode_change(s.display_mode)?;
                }
                self.display_enabled = s.display_enabled;
            }
            Signal::Reset => {
                self.instructions[..p.code.len()].copy_from_slice(&p.code);
                self.memory[DATA_SECTION_OFFSET..DATA_SECTION_OFFSET + p.data.len()]
                    .copy_from_slice(&p.data);
                self.memory[..32].fill(0);
                self.memory[monitor_ram..monitor_ram + 4].fill(0);
                self.memory[debug_ram..debug_ram + 34].fill(0);
                p.visiting = false;
                p.suspended = None;
                p.faulted = false;
                p.quit = false;
                self.reset_machine_state();
                self.jit_flush();
                self.registers[Register::Pc as usize] = WARM_VECTOR;
            }
        }
        self.state = VMState::Running;
        Ok(matches!(signal, Signal::Step))
    }
}
