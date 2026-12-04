use std::io::{Read, Write, stdin, stdout};

use crate::{
    bytecode::bytecode::Bytecode,
    exec::{
        bytecode::{InterpretResult, program::UnsafeProgram},
        tape::{OutOfRangeError, Tape},
    },
    timeline,
};

pub fn run_deopt<const FLUSH: bool, const USE_OPT: bool>(
    program: &mut UnsafeProgram,
    tape: &mut Tape,
) -> Result<InterpretResult, OutOfRangeError> {
    let mut stdin = stdin().lock();
    let mut stdout = stdout().lock();

    macro_rules! rangecheck {
        ($offset: expr, $range: expr) => {
            if USE_OPT && $range.contains($offset) {
                timeline!("opt");
                return Ok(InterpretResult::ToggleOpt(true));
            }
        };
    }

    loop {
        match program.get_op() {
            Bytecode::SetC(p1, value) => {
                *tape.get_mut(p1)? = value;
            }
            Bytecode::SetL(p1, p2) => {
                *tape.get_mut(p1)? = tape.get(p2)?;
            }
            Bytecode::Add(ptr, val) => {
                *tape.get_mut(ptr)? = tape.get(ptr)?.wrapping_add(val);
            }
            Bytecode::AddC(p1, p2, value) => {
                *tape.get_mut(p1)? = tape.get(p2)?.wrapping_add(value);
            }
            Bytecode::AddL(p1, p2, p3) => {
                *tape.get_mut(p1)? = tape.get(p2)?.wrapping_add(tape.get(p3)?);
            }
            Bytecode::AddLA(p1, p2) => {
                *tape.get_mut(p1)? = tape.get(p1)?.wrapping_add(tape.get(p2)?);
            }
            Bytecode::SubLC(p1, p2, value) => {
                *tape.get_mut(p1)? = tape.get(p2)?.wrapping_sub(value);
            }
            Bytecode::SubCL(p1, value, p3) => {
                *tape.get_mut(p1)? = value.wrapping_sub(tape.get(p3)?);
            }
            Bytecode::SubLL(p1, p2, p3) => {
                *tape.get_mut(p1)? = tape.get(p2)?.wrapping_sub(tape.get(p3)?);
            }
            Bytecode::MulC(p1, p2, value) => {
                *tape.get_mut(p1)? = tape.get(p2)?.wrapping_mul(value);
            }
            Bytecode::MulL(p1, p2, p3) => {
                *tape.get_mut(p1)? = tape.get(p2)?.wrapping_mul(tape.get(p3)?);
            }

            Bytecode::MulAddC(p1, value, p3, factor) => {
                *tape.get_mut(p1)? = value.wrapping_add(tape.get(p3)?.wrapping_mul(factor));
            }
            Bytecode::MulAddL(p1, p2, p3, factor) => {
                *tape.get_mut(p1)? = tape
                    .get(p2)?
                    .wrapping_add(tape.get(p3)?.wrapping_mul(factor));
            }

            Bytecode::In(p1) => {
                let mut buf = [0u8; 1];
                *tape.get_mut(p1)? = if stdin.read_exact(&mut buf).is_ok() {
                    buf[0]
                } else {
                    0
                };
            }

            Bytecode::Out(p1) => {
                let _ = stdout.write(&[tape.get(p1)?]);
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
                if tape.get(p1)? == 0 {
                    program.jump_relative(a2);
                    continue;
                }
            }
            Bytecode::JumpIfNotZero(p1, a2) => {
                if tape.get(p1)? != 0 {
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
                while tape.get(ptr)? != 0 {
                    tape.offset(delta.get());
                }
            }
            Bytecode::End => {
                return Ok(InterpretResult::End);
            }

            Bytecode::SetCSetC(p1, c1, p2, c2) => {
                *tape.get_mut(p1)? = c1;
                *tape.get_mut(p2)? = c2;
            }
            Bytecode::AddAdd(p1, c1, p2, c2) => {
                *tape.get_mut(p1)? = tape.get(p1)?.wrapping_add(c1);

                *tape.get_mut(p2)? = tape.get(p2)?.wrapping_add(c2);
            }
            Bytecode::AddSetC(p1, c1, p2, c2) => {
                *tape.get_mut(p1)? = tape.get(p1)?.wrapping_add(c1);

                *tape.get_mut(p2)? = c2;
            }
            Bytecode::MulAddMulAdd {
                src,
                dst1,
                dst2_rel,
                val1,
                val2,
            } => {
                let v = tape.get(src)?;
                *tape.get_mut(dst1)? = tape.get(dst1)?.wrapping_add(v.wrapping_mul(val1));

                *tape.get_mut(src.wrapping_add(dst2_rel as i16))? = tape
                    .get(src.wrapping_add(dst2_rel as i16))?
                    .wrapping_add(v.wrapping_mul(val2));
            }
            Bytecode::OutOut(p1, p2) => {
                let _ = stdout.write(&[tape.get(p1)?, tape.get(p2)?]);
                if FLUSH {
                    let _ = stdout.flush();
                }
            }
        }

        program.next();
    }
}
