use std::{fmt::Debug, marker::PhantomData, ops::Range};

use crate::TAPE_LENGTH;

pub struct OutOfRangeError {
    index: i16,
    offset: i32,
    kind: String,
}
impl Debug for OutOfRangeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let OutOfRangeError {
            index,
            offset,
            kind,
        } = self;
        write!(f, "Out of range: {kind} ${index}(offset: {offset})")
    }
}

pub struct Tape {
    tape: [u8; TAPE_LENGTH],
    offset: i32,
}

impl Tape {
    pub fn new(mul_offset: u8) -> Self {
        Self {
            tape: [0; TAPE_LENGTH],
            offset: mul_offset as i32,
        }
    }
    pub fn get(&self, index: i16) -> Result<u8, OutOfRangeError> {
        self.tape
            .get((index as i32 + self.offset) as usize)
            .copied()
            .ok_or_else(|| OutOfRangeError {
                index,
                offset: self.offset,
                kind: String::from("reading"),
            })
    }
    pub fn get_mut(&mut self, index: i16) -> Result<&mut u8, OutOfRangeError> {
        self.tape
            .get_mut((index as i32 + self.offset) as usize)
            .ok_or_else(|| OutOfRangeError {
                index,
                offset: self.offset,
                kind: String::from("writing"),
            })
    }
    pub fn get_offset(&self) -> i32 {
        self.offset
    }
    pub fn offset(&mut self, size: i16) {
        self.offset += size as i32;
    }
}

const TAPE_RANGE: Range<isize> = 0..65536;

pub struct UnsafeTape<'a> {
    root_addr: usize,
    curr: *mut u8,
    _marker: PhantomData<&'a mut [u8]>,
    inner_offset: &'a mut i32,
}

impl<'a> UnsafeTape<'a> {
    pub fn new(tape: &'a mut Tape) -> UnsafeTape<'a> {
        let ptr = tape.tape.as_mut_ptr();
        UnsafeTape {
            root_addr: ptr.addr(),
            curr: ptr.wrapping_offset(tape.offset as isize),
            _marker: PhantomData,
            inner_offset: &mut tape.offset,
        }
    }

    fn absolute_tapeidx(&self, ptr: *const u8) -> isize {
        ptr.addr().wrapping_sub(self.root_addr) as isize
    }

    pub fn get_safe(&self, index: i16) -> Result<u8, OutOfRangeError> {
        let ptr = self.curr.wrapping_offset(index as isize);
        if TAPE_RANGE.contains(&self.absolute_tapeidx(ptr)) {
            Ok(unsafe { *ptr })
        } else {
            Err(OutOfRangeError {
                index,
                offset: self.get_offset(),
                kind: "reading".to_string(),
            })
        }
    }
    /// この関数は共有参照から可変ポインタを生成します
    /// 可変操作が可能であるかは呼び出し元が判定してください
    pub fn get_ptr(&self, index: i16) -> *mut u8 {
        let ptr = self.curr.wrapping_offset(index as isize);
        if cfg!(feature = "debug") && !TAPE_RANGE.contains(&self.absolute_tapeidx(ptr)) {
            panic!(
                "[UNSAFE!!]: OUT OF RANGE AT UNSAFE CODE, ptr: {}",
                self.absolute_tapeidx(ptr)
            );
        }
        ptr
    }
    pub fn get_offset(&self) -> i32 {
        self.absolute_tapeidx(self.curr) as i32
    }
    pub fn offset(&mut self, size: i16) {
        self.curr = self.curr.wrapping_offset(size as isize);
    }
}
impl<'a> core::ops::Index<i16> for UnsafeTape<'a> {
    type Output = u8;
    fn index(&self, index: i16) -> &u8 {
        unsafe { self.get_ptr(index).as_ref_unchecked() }
    }
}
impl<'a> core::ops::IndexMut<i16> for UnsafeTape<'a> {
    fn index_mut(&mut self, index: i16) -> &mut u8 {
        // 可変参照を持っている状態で&mutに変換しており、エイリアシング違反はありません
        unsafe { self.get_ptr(index).as_mut_unchecked() }
    }
}
impl<'a> Drop for UnsafeTape<'a> {
    fn drop(&mut self) {
        *self.inner_offset = self.get_offset();
    }
}
