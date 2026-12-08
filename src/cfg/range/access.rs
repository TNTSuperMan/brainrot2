use std::{
    cmp::{max, min},
    collections::{HashMap, HashSet},
    ops::RangeInclusive,
};

use crate::cfg::cfg::{CFG, CFGEdge};

pub type AccessRange = RangeInclusive<i16>;

pub fn extend_range(range: &Option<AccessRange>, point: i16) -> Option<AccessRange> {
    Some(if let Some(r) = range {
        (min(*r.start(), point))..=(max(*r.end(), point))
    } else {
        point..=point
    })
}

pub struct AccessRangeComputer<'a> {
    cfg: &'a CFG,
    cache: HashMap<usize, Option<AccessRange>>,
    visiting: HashSet<usize>,
}
impl<'a> AccessRangeComputer<'a> {
    pub fn new(cfg: &'a CFG) -> Self {
        Self {
            cfg,
            cache: HashMap::new(),
            visiting: HashSet::new(),
        }
    }
    pub fn compute_from_head(&mut self, block_i: usize) -> Option<AccessRange> {
        if let Some(cached) = self.cache.get(&block_i) {
            return cached.clone();
        }

        if self.visiting.contains(&block_i) {
            return None;
        }
        self.visiting.insert(block_i);

        let mut range = None;
        let block = &self.cfg.0[block_i];
        block.extend_access_range(&mut range);
        if !block.has_offset() {
            for succ in block.edge.successor() {
                if let Some(succ_range) = self.compute_from_head(succ) {
                    range = if let Some(current_range) = range {
                        Some(
                            min(*current_range.start(), *succ_range.start())
                                ..=max(*current_range.end(), *succ_range.end()),
                        )
                    } else {
                        Some(succ_range)
                    };
                }
            }
        }

        self.visiting.remove(&block_i);
        self.cache.insert(block_i, range.clone());
        range
    }
    pub fn compute_from_edge(&mut self, block_i: usize) -> Option<AccessRange> {
        let mut range = None;
        let block = &self.cfg.0[block_i];

        // エッジのポインタから範囲を初期化
        if let CFGEdge::Branch { pointer, .. } | CFGEdge::BranchWithIRAt { pointer, .. } =
            &block.edge
        {
            range = extend_range(&range, *pointer);
        }

        // 後続ブロックから範囲を取得
        for succ in block.edge.successor() {
            let caller_visiting = std::mem::take(&mut self.visiting);
            if let Some(succ_range) = self.compute_from_head(succ) {
                range = if let Some(current_range) = range {
                    Some(
                        min(*current_range.start(), *succ_range.start())
                            ..=max(*current_range.end(), *succ_range.end()),
                    )
                } else {
                    Some(succ_range)
                };
            }
            self.visiting = caller_visiting;
        }

        range
    }
}
