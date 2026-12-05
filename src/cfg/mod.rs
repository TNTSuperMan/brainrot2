use crate::cfg::cfg::CFG;

pub mod cfg;
pub mod dot;
pub mod opt;
pub mod parse;
pub mod range;

impl CFG {
    pub fn insts_len(&self) -> usize {
        self.0
            .iter()
            .map(|block| if block.alive { block.insts.len() } else { 0 })
            .sum()
    }
    pub fn optimize_heavy(&mut self) {
        for _ in 0..3 {
            self.step();
        }
    }
    pub fn step(&mut self) {
        self.inline_branch();
        self.inline_deepbranch();
        self.inline_flow();
        self.fold_jump();
        self.fold_ref();
        self.fold_const();
        self.eliminate_dead_code();
        self.eliminate_dead_instruction();
    }
}
