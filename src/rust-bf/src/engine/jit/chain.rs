//! Bounded sequences of straight-line arithmetic and terminating affine loops.
//! All offsets refer to the pointer at entry. A single range proof covers
//! intermediate pointer excursions, including excursions with no cell access.
use super::super::{Error, FastOp, Machine, Op, Program, Stop, NO_FAST_OP};

#[derive(Debug)]
enum Update {
    Add(isize, u16),
    Take(isize, u16),
    Accumulate(isize, u16),
}

#[derive(Debug)]
pub(super) struct Chain {
    updates: Vec<Update>,
    low: isize,
    high: isize,
    advance: isize,
    pub(super) next: usize,
    pub(super) cost: u64,
}

impl Chain {
    pub(super) fn collect(p: &Program, start: usize) -> Option<Self> {
        let mut s = Self {
            updates: Vec::new(),
            low: 0,
            high: 0,
            advance: 0,
            next: start,
            cost: 0,
        };
        let mut transfers = 0;
        while s.cost < 24 && s.updates.len() < 64 && s.next < p.code.len() {
            let index = p.fast_at[s.next];
            let origin = s.advance;
            if index == NO_FAST_OP {
                match p.code[s.next].op {
                    Op::Add(n) => s.updates.push(Update::Add(origin, n)),
                    Op::Move(d) => s.advance = origin.checked_add(d)?,
                    _ => break,
                }
                s.next += 1;
            } else {
                let (arithmetic, factor, next) = match &p.fast[index as usize] {
                    FastOp::Affine {
                        arithmetic,
                        inverse,
                        next,
                    } => (arithmetic, Some(inverse.wrapping_neg()), *next),
                    FastOp::Block { arithmetic, next } => (arithmetic, None, *next),
                    _ => break,
                };
                if s.updates.len() + arithmetic.changes.len() + 1 > 64 {
                    break;
                }
                if let Some(factor) = factor {
                    s.updates.push(Update::Take(origin, factor));
                    transfers += 1;
                }
                for &(offset, delta) in &arithmetic.changes {
                    let at = origin.checked_add(offset)?;
                    s.updates.push(if factor.is_some() {
                        Update::Accumulate(at, delta)
                    } else {
                        Update::Add(at, delta)
                    });
                }
                s.low = s.low.min(origin.checked_add(arithmetic.minimum)?);
                s.high = s.high.max(origin.checked_add(arithmetic.maximum)?);
                s.advance = origin.checked_add(arithmetic.advance)?;
                s.next = next;
            }
            s.low = s.low.min(s.advance);
            s.high = s.high.max(s.advance);
            s.cost += 1;
        }
        (transfers >= 2 && s.cost >= 4).then_some(s)
    }

    pub(super) fn execute(&self, m: &mut Machine) -> bool {
        if !m.range_fits(self.low, self.high) {
            return false;
        }
        let origin = m.pointer as isize;
        let Some(cells) = m.uncached_cells() else {
            return false;
        };
        let mut multiplier = 0u16;
        for update in &self.updates {
            match *update {
                Update::Add(at, n) => {
                    let dst = &mut cells[(origin + at) as usize];
                    *dst = dst.wrapping_add(n);
                }
                Update::Take(at, factor) => {
                    let src = &mut cells[(origin + at) as usize];
                    multiplier = src.wrapping_mul(factor);
                    *src = 0;
                }
                Update::Accumulate(at, n) => {
                    let dst = &mut cells[(origin + at) as usize];
                    *dst = dst.wrapping_add(n.wrapping_mul(multiplier));
                }
            }
        }
        m.pc = self.next;
        m.pointer = (origin + self.advance) as usize;
        true
    }
}

#[derive(Default)]
pub(super) struct Chains {
    starts: Vec<u32>,
    chains: Vec<Chain>,
}

impl Chains {
    pub(super) fn collect(p: &Program) -> Self {
        let mut result = Self::default();
        let mut start = 0;
        while start < p.code.len() {
            let fast = p.fast_at[start];
            if fast != NO_FAST_OP
                && matches!(
                    p.fast[fast as usize],
                    FastOp::Block { .. } | FastOp::Affine { .. }
                )
            {
                if let Some(chain) = Chain::collect(p, start) {
                    if result.starts.is_empty() {
                        result.starts.resize(p.fast.len(), NO_FAST_OP);
                    }
                    result.starts[fast as usize] = result.chains.len() as u32;
                    start = chain.next;
                    result.chains.push(chain);
                    continue;
                }
            }
            start += 1;
        }
        result
    }

    pub(super) fn run(&self, m: &mut Machine, p: &Program, budget: u64) -> Result<Stop, Error> {
        m.run_impl::<false>(p, budget, None, |m, fast, remaining| {
            let chain = self.at(fast)?;
            // run_impl has charged the first constituent dispatch.
            let extra = chain.cost - 1;
            (remaining >= extra && m.dispatches <= u64::MAX - extra && chain.execute(m))
                .then_some(extra)
        })
    }

    #[inline]
    pub(super) fn at(&self, fast: u32) -> Option<&Chain> {
        self.starts
            .get(fast as usize)
            .and_then(|&id| self.chains.get(id as usize))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::Stop;

    #[test]
    fn matches_constituent_dispatches_at_every_cut_and_error() {
        // Two different odd loop steps, overlapping destinations, input,
        // output, and a host event at the end of the arithmetic stretch.
        let source = ">+[->+>+++<<]>[<++>+++]>[<+++>-]<.,!?";
        let batch = Program::parse(source, true, true).unwrap();
        let chains = Chains::collect(&batch);
        assert!(chains.at(batch.fast_at[0]).is_some());
        for size in [1, 3, 9] {
            for wrap in [false, true] {
                for limit in 0..20 {
                    for initial_count in [0, u64::MAX - 2] {
                        let mut a = Machine::allocate(size, wrap).unwrap();
                        let mut b = Machine::allocate(size, wrap).unwrap();
                        for m in [&mut a, &mut b] {
                            m.dispatches = initial_count;
                            for i in 0..size {
                                m.write_cell(i, u16::MAX - i as u16);
                            }
                        }
                        for budget in [limit, 1, 45, 19, 20] {
                            let want = a.run(&batch, budget);
                            let got = chains.run(&mut b, &batch, budget);
                            assert_eq!(got, want);
                            assert_eq!(
                                (a.pc, a.pointer, a.dispatches, a.pending_input),
                                (b.pc, b.pointer, b.dispatches, b.pending_input)
                            );
                            assert_eq!(a.tape(), b.tape());
                            match want {
                                Ok(Stop::Input) => {
                                    a.provide_input(37).unwrap();
                                    b.provide_input(37).unwrap();
                                }
                                Err(_) | Ok(Stop::Halted) => break,
                                _ => (),
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn cached_predicates_and_deferred_values_use_original_operations() {
        let program = Program::parse(">+[->+<]>[<++>-]<.", true, false).unwrap();
        let chains = Chains::collect(&program);
        let chain = chains.at(program.fast_at[0]).unwrap();
        for overlay in [false, true] {
            let mut m = Machine::new(8192).unwrap();
            if overlay {
                assert!(m.tape.assign_uniform(1, 65, 1, 0, 3));
            } else {
                let (slot, _) = m.zero_cache.prepare(1, 1);
                m.zero_cache.remember(slot, 1, 12);
            }
            assert!(!chain.execute(&mut m));
            assert_eq!(
                chains.run(&mut m, &program, 100).unwrap(),
                Stop::Output(if overlay { 14 } else { 2 })
            );
        }
    }
}
