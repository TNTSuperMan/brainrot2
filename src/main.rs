use std::{collections::HashMap, convert::Infallible, env::args, fs, io::Read, process::ExitCode};

use crate::{
    bytecode::{build::build_bytecode, bytecode::Bytecode, int::debug_exec_bytecode, toc},
    cfg::{cfg::CFG, dot::cfg_to_dot, range::OffsetRange},
    exec::{bytecode::run, exec, ir::exec_ir_with_poll, tape::Tape},
    ir::ir::IR,
    log::start,
};

mod bytecode;
mod cfg;
mod exec;
mod ir;
mod log;

pub const TAPE_LENGTH: usize = 65536;

fn gen_bytecode(
    code: &str,
) -> (
    (Vec<Bytecode>, HashMap<usize, usize>),
    HashMap<usize, OffsetRange>,
    u8,
) {
    let (ir, mul_offset) = IR::parse(code).unwrap();
    let mut cfg = CFG::new(&ir);
    cfg.optimize_heavy();
    let offset_ranges = cfg.compute_offset_ranges();
    (
        build_bytecode(&cfg, &offset_ranges).unwrap(),
        offset_ranges,
        mul_offset,
    )
}

fn main() -> ExitCode {
    start();
    if let [_, kind, file] = args().collect::<Vec<String>>().as_slice() {
        let code = if kind == "run_fuzz" {
            let mut str = String::new();
            std::io::stdin().read_to_string(&mut str).unwrap();
            str
        } else {
            fs::read_to_string(file).unwrap()
        };
        match kind.as_str() {
            "dump_ir" => {
                let (ir, _) = IR::parse(&code).unwrap();
                for (i, op) in ir.into_iter().enumerate() {
                    println!("%{i} {op:?}");
                }
            }
            "dump_cfg" => {
                let (ir, _) = IR::parse(&code).unwrap();
                let cfg = CFG::new(&ir);
                println!("{cfg:?}");
            }
            "dump_opt_cfg" => {
                let (ir, _) = IR::parse(&code).unwrap();
                let mut cfg = CFG::new(&ir);
                cfg.optimize_heavy();
                println!("{cfg:?}");
            }
            "dot_cfg" => {
                let (ir, _) = IR::parse(&code).unwrap();
                let cfg = CFG::new(&ir);
                println!("{}", cfg_to_dot(&cfg));
            }
            "dot_opt_cfg" => {
                let (ir, _) = IR::parse(&code).unwrap();
                let mut cfg = CFG::new(&ir);
                cfg.optimize_heavy();
                println!("{}", cfg_to_dot(&cfg));
            }
            "dump_bytecode" => {
                for (i, c) in gen_bytecode(&code).0.0.iter().enumerate() {
                    println!("%{i}  \t{c:?}");
                }
            }
            "dump_classic_bytecode" => {
                for c in gen_bytecode(&code).0.0 {
                    println!("{c:?}");
                }
            }
            "exec_ir" => {
                let (ir, mul_offset) = IR::parse(&code).unwrap();
                let mut tape = Tape::new(mul_offset);
                timeline!("ir init");
                exec_ir_with_poll::<false, Infallible, _>(&ir, &mut tape, &mut |_| None).unwrap();
                timeline!("fin");
            }
            "exec_bytecode" => {
                let ((bytecodes, _), _, mul_offset) = gen_bytecode(&code);
                let mut tape = Tape::new(mul_offset);
                timeline!("bc init");
                run::<false>(&bytecodes, 0, &mut tape, false).unwrap();
                timeline!("fin");
            }
            "check_exec_counts" => {
                let ((bytecodes, _), _, mul_offset) = gen_bytecode(&code);
                let counts =
                    debug_exec_bytecode::<true>(&bytecodes, mul_offset as i16, [0; TAPE_LENGTH], 0);
                for (i, count) in counts.iter().enumerate() {
                    println!("{} \t{:?}", (count + 1).ilog2(), bytecodes[i]);
                }
            }
            "dump_ir_map" => {
                let ((_, ir_map), ..) = gen_bytecode(&code);
                println!("{:?}", ir_map);
            }
            "dump_offsetrange" => {
                let (_, offset_ranges, ..) = gen_bytecode(&code);
                println!("{:?}", offset_ranges);
            }
            "run" | "run_fuzz" => match exec::<false>(&code) {
                Ok(()) => {}
                Err(e) => {
                    eprintln!("{e:?}");
                    return ExitCode::FAILURE;
                }
            },
            "run_flush" => match exec::<true>(&code) {
                Ok(()) => {}
                Err(e) => {
                    eprintln!("{e:?}");
                    return ExitCode::FAILURE;
                }
            },
            "out_c" => {
                let ((bytecodes, _), _, mul_offset) = gen_bytecode(&code);
                println!("{}", toc::bc_to_c(&bytecodes, mul_offset));
            }
            "opt_test" => {
                let (ir, _) = IR::parse(&code).unwrap();
                let mut cfg = CFG::new(&ir);
                let mut old_hash = 0;

                for i in 0.. {
                    let hash = {
                        let mut hasher = std::hash::DefaultHasher::new();
                        <CFG as std::hash::Hash>::hash(&cfg, &mut hasher);
                        <std::hash::DefaultHasher as std::hash::Hasher>::finish(&hasher)
                    };
                    if old_hash == hash {
                        break;
                    }
                    old_hash = hash;
                    println!("{i}th {hash:016X} score: {}", cfg.insts_len());
                    cfg.step();
                    std::thread::sleep(std::time::Duration::from_secs(1));
                }
                println!("{cfg:?}");
            }
            _ => {
                eprintln!("unknown kind");
                return ExitCode::FAILURE;
            }
        }
        ExitCode::SUCCESS
    } else {
        eprintln!("usage: brainrot2 [kind] [file]");
        ExitCode::FAILURE
    }
}
