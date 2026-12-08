use std::collections::HashMap;

use crate::cfg::{cfg::CFG, range::access::AccessRangeComputer};

mod access;
mod block;
mod range;

pub use range::OffsetRange;

impl CFG {
    pub fn compute_offset_ranges(&self) -> HashMap<usize, OffsetRange> {
        let mut map = HashMap::new();
        let mut comp = AccessRangeComputer::new(self);

        if let Some(access) = comp.compute_from_head(0) {
            map.insert(0, OffsetRange::from(access));
        }

        for (block_i, block) in self.0.iter().enumerate().skip(1) {
            if block.has_offset()
                && let Some(access) = comp.compute_from_edge(block_i)
            {
                map.insert(block_i, OffsetRange::from(access));
            }
        }

        map
    }
}
