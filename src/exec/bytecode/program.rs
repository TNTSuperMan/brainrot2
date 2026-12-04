use std::marker::PhantomData;

use crate::bytecode::bytecode::Bytecode;

pub struct UnsafeProgram<'a> {
    #[cfg(feature = "debug")]
    origin: &'a [Bytecode],
    ptr: *const Bytecode,
    _marker: PhantomData<&'a [Bytecode]>,
}

impl<'a> UnsafeProgram<'a> {
    pub fn new(bytecodes: &'a [Bytecode], pc: usize) -> Self {
        Self {
            #[cfg(feature = "debug")]
            origin: bytecodes,
            ptr: unsafe { bytecodes.as_ptr().add(pc) },
            _marker: PhantomData,
        }
    }
    pub fn get_op(&self) -> Bytecode {
        #[cfg(feature = "debug")]
        {
            let index = unsafe { self.ptr.offset_from(self.origin.as_ptr()) };
            self.origin.get(index as usize).copied().unwrap_or_else(|| {
                panic!("[UNSAFE!!]: OUT OF RANGE PROGRAM READ AT UNSAFE CODE, index: {index}")
            })
        }
        #[cfg(not(feature = "debug"))]
        {
            unsafe { *self.ptr }
        }
    }
    pub fn next(&mut self) {
        self.ptr = unsafe { self.ptr.add(1) };
    }
    pub fn jump_relative(&mut self, addr: i32) {
        self.ptr = unsafe { self.ptr.offset(addr as isize) };
    }
}
