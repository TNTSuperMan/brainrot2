use std::{
    collections::HashMap,
    num::TryFromIntError,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};

use crate::{
    bytecode::{build::build_bytecode, bytecode::Bytecode},
    cfg::cfg::CFG,
    ir::ir::IR,
    timeline,
};

type PollRes = (Vec<Bytecode>, HashMap<usize, usize>);

pub enum PollState {
    BeforeJoin(thread::JoinHandle<Result<PollRes, TryFromIntError>>),
    Joined(PollRes),
    Errored,
}

pub struct BytecodeComputePoller {
    state: PollState,
    is_finished: Arc<AtomicBool>,
}
impl BytecodeComputePoller {
    pub fn init(ir_arc: Arc<[IR]>) -> Self {
        let is_finished = Arc::new(AtomicBool::new(false));

        let finished_clone = is_finished.clone();

        let join_handle = thread::spawn(move || {
            timeline!("building cfg");

            let mut cfg = CFG::new(&ir_arc);
            drop(ir_arc);
            timeline!("cfg builded, optimizing");

            cfg.optimize_heavy();
            timeline!("optimized, computing range");

            let offset_ranges = cfg.compute_offset_ranges();
            timeline!("range computed, building bytecode");

            let bytecode_result = build_bytecode(&cfg, &offset_ranges);
            timeline!("bytecode builded");

            finished_clone.store(true, Ordering::Release);

            bytecode_result
        });

        Self {
            state: PollState::BeforeJoin(join_handle),
            is_finished,
        }
    }
    pub fn poll(&mut self, pc: usize) -> Option<(Vec<Bytecode>, usize, usize)> {
        if self.is_finished.load(Ordering::Acquire) {
            if let PollState::Joined(res) = &mut self.state {
                if let Some(to) = res.1.get(&pc).copied() {
                    Some((std::mem::take(&mut res.0), to, pc))
                } else {
                    None
                }
            } else {
                let PollState::BeforeJoin(handle) =
                    std::mem::replace(&mut self.state, PollState::Errored)
                else {
                    unreachable!();
                };
                match handle.join() {
                    Ok(Ok(res)) => {
                        if let Some(to) = res.1.get(&pc).copied() {
                            Some((res.0, to, pc))
                        } else {
                            self.state = PollState::Joined(res);
                            None
                        }
                    }
                    _ => {
                        self.is_finished.store(false, Ordering::Release);
                        None
                    }
                }
            }
        } else {
            None
        }
    }
}
