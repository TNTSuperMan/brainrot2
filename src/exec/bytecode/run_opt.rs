use std::io::{Read, Write, stdin, stdout};

use crate::{
    bytecode::bytecode::Bytecode,
    exec::{
        bytecode::{InterpretResult, program::UnsafeProgram},
        tape::{OutOfRangeError, UnsafeTape},
    },
    timeline,
};

#[allow(unsafe_op_in_unsafe_fn)]
pub unsafe fn run_opt<const FLUSH: bool>(
    program: &mut UnsafeProgram,
    tape: &mut UnsafeTape,
) -> Result<InterpretResult, OutOfRangeError> {
    let mut stdin = stdin().lock();
    let mut stdout = stdout().lock();

    macro_rules! rangecheck {
        ($offset: expr, $range: expr) => {
            if !$range.contains($offset) {
                timeline!("deopt");
                return Ok(InterpretResult::ToggleOpt(false));
            }
        };
    }

    loop {
        match program.get_op() {
            Bytecode::SetC(p1, value) => {
                tape[p1] = value;
            }
            Bytecode::SetL(p1, p2) => {
                tape[p1] = tape[p2];
            }
            Bytecode::Add(ptr, val) => {
                tape[ptr] = tape[ptr].wrapping_add(val);
            }
            Bytecode::AddC(p1, p2, value) => {
                tape[p1] = tape[p2].wrapping_add(value);
            }
            Bytecode::AddL(p1, p2, p3) => {
                tape[p1] = tape[p2].wrapping_add(tape[p3]);
            }
            Bytecode::AddLA(p1, p2) => {
                tape[p1] = tape[p1].wrapping_add(tape[p2]);
            }
            Bytecode::SubLC(p1, p2, value) => {
                tape[p1] = tape[p2].wrapping_sub(value);
            }
            Bytecode::SubCL(p1, value, p3) => {
                tape[p1] = value.wrapping_sub(tape[p3]);
            }
            Bytecode::SubLL(p1, p2, p3) => {
                tape[p1] = tape[p2].wrapping_sub(tape[p3]);
            }
            Bytecode::MulC(p1, p2, value) => {
                tape[p1] = tape[p2].wrapping_mul(value);
            }
            Bytecode::MulL(p1, p2, p3) => {
                tape[p1] = tape[p2].wrapping_mul(tape[p3]);
            }

            Bytecode::MulAddC(p1, value, p3, factor) => {
                tape[p1] = value.wrapping_add(tape[p3].wrapping_mul(factor));
            }
            Bytecode::MulAddL(p1, p2, p3, factor) => {
                tape[p1] = tape[p2].wrapping_add(tape[p3].wrapping_mul(factor));
            }

            Bytecode::In(p1) => {
                let mut buf = [0u8; 1];
                tape[p1] = if stdin.read_exact(&mut buf).is_ok() {
                    buf[0]
                } else {
                    0
                };
            }

            Bytecode::Out(p1) => {
                let _ = stdout.write(&[tape[p1]]);
                if FLUSH {
                    let _ = stdout.flush();
                }
            }
            Bytecode::OutConst(v1) => {
                let _ = stdout.write(&[v1]);
                if FLUSH {
                    let _ = stdout.flush();
                }
            }
            Bytecode::Jump(a1) => {
                program.jump_relative(a1);
                continue;
            }
            Bytecode::JumpIfZero(p1, a2) => {
                if tape[p1] == 0 {
                    program.jump_relative(a2);
                    continue;
                }
            }
            Bytecode::JumpIfNotZero(p1, a2) => {
                if tape[p1] != 0 {
                    program.jump_relative(a2);
                    continue;
                }
            }
            Bytecode::Offset(o1) => {
                tape.offset(o1.get());
            }
            Bytecode::OffsetWithRangeCheck(o1, range) => {
                rangecheck!(tape.get_offset() + o1.get() as i32, range);
                tape.offset(o1.get());
            }
            Bytecode::RangeCheck(range) => {
                rangecheck!(tape.get_offset(), range);
            }
            Bytecode::FindZero(ptr, delta) => {
                while tape.get_safe(ptr)? != 0 {
                    tape.offset(delta.get());
                }
            }
            Bytecode::End => {
                return Ok(InterpretResult::End);
            }

            Bytecode::SetCSetC(p1, c1, p2, c2) => {
                tape[p1] = c1;
                tape[p2] = c2;
            }
            Bytecode::AddAdd(p1, c1, p2, c2) => {
                tape[p1] = tape[p1].wrapping_add(c1);
                tape[p2] = tape[p2].wrapping_add(c2);
            }
            Bytecode::AddSetC(p1, c1, p2, c2) => {
                tape[p1] = tape[p1].wrapping_add(c1);
                tape[p2] = c2;
            }
            Bytecode::MulAddMulAdd {
                src,
                dst1,
                dst2_rel,
                val1,
                val2,
            } => {
                let v = tape[src];
                tape[dst1] = tape[dst1].wrapping_add(v.wrapping_mul(val1));
                let dst2 = src + dst2_rel as i16;
                tape[dst2] = tape[dst2].wrapping_add(v.wrapping_mul(val2));
            }
            Bytecode::OutOut(p1, p2) => {
                let _ = stdout.write(&[tape[p1], tape[p2]]);
                if FLUSH {
                    let _ = stdout.flush();
                }
            }
        }

        program.next();
    }
}
