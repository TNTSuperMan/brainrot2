use std::{collections::HashMap, num::TryFromIntError, sync::Arc, thread};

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
}
impl BytecodeComputePoller {
    pub fn init(ir_arc: Arc<[IR]>) -> Self {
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

            bytecode_result
        });

        Self {
            state: PollState::BeforeJoin(join_handle),
        }
    }
    pub fn poll(&mut self, pc: usize) -> Option<(Vec<Bytecode>, usize, usize)> {
        fn try_osr(jumptable: &HashMap<usize, usize>, pc: usize) -> Option<usize> {
            jumptable.get(&pc).copied()
        }
        match &mut self.state {
            PollState::BeforeJoin(handle) => {
                if handle.is_finished() {
                    let PollState::BeforeJoin(handle) =
                        std::mem::replace(&mut self.state, PollState::Errored)
                    else {
                        unreachable!();
                    };
                    match handle.join() {
                        Ok(Ok((bytecodes, jumptable))) => match try_osr(&jumptable, pc) {
                            Some(to) => Some((bytecodes, to, pc)),
                            None => {
                                self.state = PollState::Joined((bytecodes, jumptable));
                                None
                            }
                        },
                        Ok(Err(err)) => {
                            eprintln!("failed to build bytecode: {err:?}");
                            None
                        }
                        Err(err) => {
                            eprintln!("bytecode build thread panicked.");
                            if let Some(msg) = err.downcast_ref::<&str>() {
                                eprintln!("{msg}")
                            } else if let Some(msg) = err.downcast_ref::<String>() {
                                eprintln!("{msg}")
                            } else {
                                eprintln!("[unknown panic payload, {:?}]", err.type_id())
                            }
                            None
                        }
                    }
                } else {
                    None
                }
            }
            PollState::Joined((bytecodes, jumptable)) => {
                try_osr(jumptable, pc).map(|to| (std::mem::take(bytecodes), to, pc))
            }
            PollState::Errored => None,
        }
    }
}
