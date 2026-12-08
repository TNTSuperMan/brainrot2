use std::fmt::Debug;

use crate::{TAPE_LENGTH, cfg::range::access::AccessRange};

#[derive(Clone, Copy)]
pub struct OffsetRange {
    start: i16,
    end: u16,
}
impl OffsetRange {
    pub fn start(&self) -> i16 {
        self.start
    }
    pub fn end(&self) -> u16 {
        self.end
    }
}
impl Debug for OffsetRange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}..={}", self.start, self.end)
    }
}
impl From<AccessRange> for OffsetRange {
    fn from(value: AccessRange) -> Self {
        OffsetRange {
            start: 0 - *value.start(),
            end: ((TAPE_LENGTH - 1) as u16).wrapping_sub_signed(*value.end()),
        }
    }
}
impl OffsetRange {
    pub fn contains(&self, offset: i32) -> bool {
        (self.start as i32) <= offset && offset <= (self.end as i32)
    }
}
