use crate::cfg::{
    cfg::{CFG, CFGEdge, CFGExpr, CFGOp, CFGValue},
    opt::cellstate::CellState,
};

impl CFG {
    fn internal_inline_branch(&mut self, block_i: usize) {
        if !self.0[block_i].alive {
            return;
        }

        let (pointer, zero, nonzero) = match self.0[block_i].edge {
            CFGEdge::Jump(..) => return,
            CFGEdge::Branch {
                pointer,
                zero,
                nonzero,
            }
            | CFGEdge::BranchWithIRAt {
                pointer,
                zero,
                nonzero,
                ir_at: _,
            } => (
                pointer + self.0[block_i].offset.map_or(0, |step| step.get()),
                zero,
                nonzero,
            ),
            CFGEdge::FindZeroAndJump { .. } => return,
            CFGEdge::End => return,
        };

        let last_assign = self.0[block_i]
            .insts
            .iter()
            .rev()
            .find(|&inst| inst.writes() == Some(pointer));
        if let Some(last_assign) = last_assign {
            if let CFGOp::Assign(_, CFGExpr::Value(CFGValue::Const(val))) = last_assign {
                self.update_edge(
                    block_i,
                    CFGEdge::Jump(if *val == 0 { zero } else { nonzero }),
                );
            }
            return;
        }
        match self.get_cellstate(block_i, pointer) {
            CellState::Const(0) => self.update_edge(block_i, CFGEdge::Jump(zero)),
            CellState::Const(_) | CellState::NonZero => {
                self.update_edge(block_i, CFGEdge::Jump(nonzero))
            }
            _ => {}
        }
    }
    pub fn inline_branch_condition(&mut self) {
        for i in 0..self.0.len() {
            self.internal_inline_branch(i);
        }
    }
}
