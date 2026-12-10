//! CPU trap state is separate from the ordinary call ABI and device mailbox.
use super::{VMState, VM};
use crate::constants::*;
use ripple_asm::Register;

#[derive(Clone, Copy)]
pub(super) struct TrapFrame {
    pub pc: u16,
    pub pcb: u16,
    pub enable: u16,
    pub sb: u16,
    pub sp: u16,
    pub fp: u16,
    pub user: bool,
    pub exception: bool,
}

#[derive(Default)]
pub(super) struct IrqController {
    pub status: u16,
    pub enable: u16,
    pub busy: u16,
    pub vector_bank: u16,
    pub vector_off: u16,
    pub cause: u16,
    pub frame: Option<TrapFrame>,
    pub acknowledged: bool,
    pub stack_bank: u16,
    pub stack_top: u16,
    pub timer_period: u32,
    pub timer_deadline: Option<u64>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Instr;

    fn i(op: u8, a: u16, b: u16, c: u16) -> Instr {
        Instr::new(op, op, a, b, c)
    }
    fn vm() -> VM {
        let mut vm = VM::with_memory_size(64, 4096);
        vm.instructions = vec![i(0x42, 0, 0, 0); 128];
        vm.state = VMState::Running;
        vm.host_input_enabled = false;
        vm.irq.vector_bank = 1;
        vm.irq.vector_off = 0;
        vm.irq.enable = 5;
        vm
    }

    #[test]
    fn entry_and_return_preserve_live_call_registers_and_switch_stacks() {
        let mut vm = vm();
        for r in 3..32 {
            vm.registers[r] = (100 + r) as u16;
        }
        vm.registers[Register::Sb as usize] = 2;
        vm.registers[Register::Sp as usize] = 63;
        vm.write_csr(CSR_IRQ_SB, 3).unwrap();
        vm.write_csr(CSR_IRQ_SP, 1).unwrap();
        let before = vm.registers;
        vm.irq.status = IRQ_SW;
        vm.step().unwrap();
        assert_eq!(vm.registers[Register::Ra as usize], before[3]);
        assert_eq!(vm.registers[Register::Rab as usize], before[4]);
        assert_eq!(vm.registers[Register::Sb as usize], 3);
        assert_eq!(vm.registers[Register::Sp as usize], 1);
        assert_eq!(vm.read_csr(CSR_SAVED_SP).unwrap(), 63);
        vm.irq.enable = 0;
        vm.handle_mmio_write(HDR_IRQ_BUSY, 1);
        vm.instructions[65] = i(0x22, 0, 0, 0);
        vm.step().unwrap();
        assert_eq!(vm.registers, before);
        assert_eq!(vm.irq.enable, 5);
        assert_eq!(vm.irq.busy, 0);
    }

    #[test]
    fn ack_cannot_interrupt_restoration_or_lose_a_reasserted_source() {
        let mut vm = vm();
        vm.irq.status = IRQ_SW;
        vm.step().unwrap();
        vm.handle_mmio_write(HDR_IRQ_STATUS, IRQ_SW | 4);
        vm.handle_mmio_write(HDR_IRQ_BUSY, 1);
        vm.step().unwrap();
        assert_eq!(vm.registers[Register::Pc as usize], 2);
        assert_eq!(vm.registers[Register::Pcb as usize], 1);
        assert_eq!(vm.irq.status, IRQ_SW | 4);
        vm.interrupt_return().unwrap();
        vm.step().unwrap();
        assert_eq!(vm.irq.cause, 1);
        assert_eq!(vm.irq.status, 4);
    }

    #[test]
    fn unacknowledged_source_is_retried_and_saved_context_is_editable() {
        let mut vm = vm();
        vm.irq.status = IRQ_SW;
        vm.step().unwrap();
        vm.write_csr(CSR_EPC, 9).unwrap();
        vm.write_csr(CSR_EPCB, 0).unwrap();
        vm.write_csr(CSR_SAVED_ENABLE, 0).unwrap();
        vm.interrupt_return().unwrap();
        assert_eq!(vm.registers[Register::Pc as usize], 9);
        assert_eq!(vm.irq.status, IRQ_SW);
        assert_eq!(vm.irq.enable, 0);
        assert!(vm.interrupt_return().is_err());
        assert!(vm.write_csr(CSR_EPC, 0).is_err());
        assert!(vm.write_csr(CSR_IRQ_SB, 0).is_err());
        assert!(vm.write_csr(CSR_IRQ_SP, 64).is_err());
    }

    #[test]
    fn stopped_batches_do_not_advance_pending_timer_state() {
        let mut vm = vm();
        vm.irq.timer_period = 97;
        vm.irq.timer_deadline = Some(97);
        vm.executed_instructions = 97;
        for state in [VMState::Halted, VMState::Breakpoint] {
            vm.state = state;
            assert_eq!(vm.run_batch(1024).unwrap(), 0);
            assert_eq!(vm.irq.status, 0);
            assert_eq!(vm.irq.timer_deadline, Some(97));
        }
    }

    #[test]
    fn timer_matches_single_step_batched_and_hot_jit_execution() {
        let make = |jit| {
            let mut vm = vm();
            vm.jit_enabled = jit;
            vm.irq.enable = IRQ_TIMER;
            vm.irq.timer_period = 97;
            vm.irq.timer_deadline = Some(97);
            vm.registers[15] = 20000;
            vm.registers[16] = 23;
            vm.registers[17] = 1;
            vm.instructions[0] = i(0x0a, 15, 15, u16::MAX);
            vm.instructions[1] = i(0x16, 15, 0, u16::MAX);
            vm.instructions[2] = i(0, 0, 0, 0);
            vm.instructions[64] = i(0x0a, 5, 5, 1);
            vm.instructions[65] = i(0x12, 17, 0, 16);
            vm.instructions[66] = i(0x22, 0, 0, 0);
            vm
        };
        let mut reference = make(false);
        let mut batch = make(false);
        let mut jit = make(true);
        for _ in 0..3000 {
            let count = batch.run_batch(1024).unwrap();
            assert_eq!(jit.run_batch(1024).unwrap(), count);
            for _ in 0..count {
                reference.step().unwrap();
            }
            for other in [&reference, &jit] {
                assert_eq!(batch.registers, other.registers);
                assert_eq!(batch.memory, other.memory);
                assert_eq!(batch.executed_instructions, other.executed_instructions);
                assert_eq!(batch.irq.status, other.irq.status);
                assert_eq!(batch.irq.busy, other.irq.busy);
            }
            if matches!(batch.state, VMState::Halted) {
                break;
            }
        }
        assert!(matches!(batch.state, VMState::Halted));
        assert!(batch.registers[5] > 200);
        assert!(jit.jit_stats().unwrap().native_instructions > 0);
    }
}

impl VM {
    pub(super) fn update_irq_timer(&mut self) {
        if let Some(deadline) = self.irq.timer_deadline {
            if self.executed_instructions >= deadline {
                self.irq.status |= IRQ_TIMER;
                let period = u64::from(self.irq.timer_period);
                let elapsed = self.executed_instructions - deadline;
                self.irq.timer_deadline = self
                    .executed_instructions
                    .checked_add(period - elapsed % period);
                self.sync_irq_memory();
            }
        }
    }

    pub(super) fn interrupt_budget(&self, budget: u64) -> u64 {
        self.irq.timer_deadline.map_or(budget, |deadline| {
            budget.min(deadline.saturating_sub(self.executed_instructions).max(1))
        })
    }

    pub(super) fn read_csr(&self, csr: u16) -> Result<u16, String> {
        let frame = self.irq.frame;
        Ok(match csr {
            CSR_MMU_VERSION => 1,
            CSR_MMU_FEATURES => 3 | MMU_FEATURE_STACK_MATH | MMU_FEATURE_HOSTED,
            CSR_MMU_CONTROL => u16::from(self.mmu.enabled) | (u16::from(self.mmu.window) << 1)
                | (u16::from(self.mmu.intercept_identification) << 2) | (u16::from(self.mmu.legacy_fetch) << 3),
            CSR_DROOT_BANK => self.mmu.data_root.0,
            CSR_DROOT_OFF => self.mmu.data_root.1,
            CSR_IROOT_BANK => self.mmu.code_root.0,
            CSR_IROOT_OFF => self.mmu.code_root.1,
            CSR_WINDOW_LO => self.mmu.window_lo,
            CSR_WINDOW_HI => self.mmu.window_hi,
            CSR_TRAP_BANK => self.mmu.vector.0,
            CSR_TRAP_OFF => self.mmu.vector.1,
            CSR_TRAP_CAUSE => self.mmu.cause,
            CSR_FAULT_BANK => self.mmu.address.0,
            CSR_FAULT_OFF => self.mmu.address.1,
            CSR_SAVED_MODE => u16::from(frame.is_some_and(|f| f.user)),
            CSR_MODE => u16::from(self.mmu.user),
            CSR_MMU_FLUSH => 0,
            CSR_EPC => frame.map_or(0, |f| f.pc),
            CSR_EPCB => frame.map_or(0, |f| f.pcb),
            CSR_SAVED_ENABLE => frame.map_or(0, |f| f.enable),
            CSR_TIMER_LO => self.irq.timer_period as u16,
            CSR_TIMER_HI => (self.irq.timer_period >> 16) as u16,
            CSR_IRQ_SB => self.irq.stack_bank,
            CSR_IRQ_SP => self.irq.stack_top,
            CSR_SAVED_SB => frame.map_or(0, |f| f.sb),
            CSR_SAVED_SP => frame.map_or(0, |f| f.sp),
            CSR_SAVED_FP => frame.map_or(0, |f| f.fp),
            CSR_PENDING => self.irq.status,
            CSR_IRQ_VERSION => 2,
            _ => return Err(format!("unknown CPU control register {csr}")),
        })
    }

    pub(super) fn write_csr(&mut self, csr: u16, value: u16) -> Result<(), String> {
        match csr {
            CSR_MMU_CONTROL => {
                if value & !(3 | MMU_TRAP_ID | MMU_FETCH_CARRY) != 0 {
                    return Err("invalid MMU control".into());
                }
                self.mmu.enabled = value & 1 != 0;
                self.mmu.window = value & 2 != 0;
                self.mmu.intercept_identification = value & MMU_TRAP_ID != 0;
                self.mmu.legacy_fetch = value & MMU_FETCH_CARRY != 0;
                self.mmu.flush();
            }
            CSR_DROOT_BANK | CSR_DROOT_OFF | CSR_IROOT_BANK | CSR_IROOT_OFF | CSR_WINDOW_LO
            | CSR_WINDOW_HI | CSR_TRAP_BANK | CSR_TRAP_OFF => {
                match csr {
                    CSR_DROOT_BANK => self.mmu.data_root.0 = value,
                    CSR_DROOT_OFF => self.mmu.data_root.1 = value,
                    CSR_IROOT_BANK => self.mmu.code_root.0 = value,
                    CSR_IROOT_OFF => self.mmu.code_root.1 = value,
                    CSR_WINDOW_LO => self.mmu.window_lo = value,
                    CSR_WINDOW_HI => self.mmu.window_hi = value,
                    CSR_TRAP_BANK => self.mmu.vector.0 = value,
                    CSR_TRAP_OFF => self.mmu.vector.1 = value,
                    _ => unreachable!(),
                }
                self.mmu.flush();
            }
            CSR_SAVED_MODE => {
                if value > 1 || (value == 1 && !self.mmu.enabled) {
                    return Err("invalid saved CPU mode".into());
                }
                self.irq.frame
                    .as_mut()
                    .ok_or("saved mode outside trap")?
                    .user = value == 1;
            }
            CSR_MMU_FLUSH => {
                if value & !3 != 0 {
                    return Err("invalid MMU flush".into());
                }
                if value != 0 {
                    self.mmu.flush();
                }
                if value & 2 != 0 {
                    self.jit_flush_mappings();
                }
            }
            CSR_EPC | CSR_EPCB | CSR_SAVED_ENABLE | CSR_SAVED_SB | CSR_SAVED_SP | CSR_SAVED_FP => {
                let frame = self
                    .irq.frame
                    .as_mut()
                    .ok_or("trap state write outside an interrupt")?;
                match csr {
                    CSR_EPC => frame.pc = value,
                    CSR_EPCB => frame.pcb = value,
                    CSR_SAVED_ENABLE => frame.enable = value,
                    CSR_SAVED_SB => frame.sb = value,
                    CSR_SAVED_SP => frame.sp = value,
                    CSR_SAVED_FP => frame.fp = value,
                    _ => unreachable!(),
                }
            }
            CSR_TIMER_LO | CSR_TIMER_HI => {
                self.irq.timer_period = if csr == CSR_TIMER_LO {
                    (self.irq.timer_period & 0xffff0000) | u32::from(value)
                } else {
                    (self.irq.timer_period & 0xffff) | (u32::from(value) << 16)
                };
                // The configuration instruction itself is not a timer tick.
                self.irq.timer_deadline = (self.irq.timer_period != 0).then(|| {
                    self.executed_instructions
                        .saturating_add(1 + u64::from(self.irq.timer_period))
                });
            }
            CSR_IRQ_SB => {
                if value == 0
                    || usize::from(value) * usize::from(self.bank_size) >= self.memory.len()
                {
                    return Err("interrupt stack bank is not usable RAM".into());
                }
                self.irq.stack_bank = value;
            }
            CSR_IRQ_SP => {
                if value != 0
                    && (value >= self.bank_size
                        || self.irq.stack_bank == 0
                        || usize::from(self.irq.stack_bank) * usize::from(self.bank_size)
                            + usize::from(value)
                            >= self.memory.len())
                {
                    return Err("interrupt stack top is outside its RAM bank".into());
                }
                self.irq.stack_top = value;
            }
            CSR_PENDING => {
                self.irq.status &= !value;
                self.sync_irq_memory();
            }
            CSR_IRQ_VERSION => return Err("IRQ version is read-only".into()),
            _ => return Err(format!("unknown CPU control register {csr}")),
        }
        Ok(())
    }

    pub(super) fn interrupt_return(&mut self) -> Result<(), String> {
        let frame = self.irq.frame.ok_or("IRET outside an interrupt")?;
        if frame.user && !self.mmu.enabled {
            return Err(self.trap_error("IRET to user mode requires the MMU".into()));
        }
        self.irq.frame = None;
        if !frame.exception && !self.irq.acknowledged {
            self.irq.status |= 1 << (self.irq.cause - 1);
        }
        self.registers[Register::Pc as usize] = frame.pc;
        self.registers[Register::Pcb as usize] = frame.pcb;
        self.registers[Register::Sb as usize] = frame.sb;
        self.registers[Register::Sp as usize] = frame.sp;
        self.registers[Register::Fp as usize] = frame.fp;
        self.irq.enable = frame.enable;
        self.mmu.user = frame.user;
        self.mmu.cause = 0;
        self.irq.busy = 0;
        self.irq.cause = 0;
        self.irq.acknowledged = false;
        self.skip_pc_increment = true;
        self.sync_irq_memory();
        Ok(())
    }

    pub(super) fn trap_error(&mut self, error: String) -> String {
        self.state = VMState::Error(error.clone());
        error
    }
}
