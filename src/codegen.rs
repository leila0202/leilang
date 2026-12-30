use crate::{
    logger::log,
    parser::{Expr, ExprKind, Stmt, StmtKind, Type},
    tokenizer::OpKind,
};
use std::{collections::BTreeSet, fmt::Write};

macro_rules! emit {
    ($dst:expr $(,)?) => {
        $dst.push('\n')
    };
    ($dst:expr, $($arg:tt)*) => {
        writeln!($dst, $($arg)*).unwrap()
    };
}

enum Arg<'a> {
    Reg(&'a str),
    Imm(i64),
    StackAddr(usize),
}

enum IndentLevel {
    Top,
    SectionBody,
    FunctionBody,
    BlockBody,
}

fn emit_line(asm: &mut String, buf: &str, indent_level: IndentLevel) {
    let mut spaces = 0;
    match indent_level {
        IndentLevel::Top => {}
        IndentLevel::SectionBody => {
            spaces = 4;
        }
        IndentLevel::FunctionBody => {
            spaces = 8;
        }

        IndentLevel::BlockBody => {
            spaces = 12;
        }
    }

    emit!(asm, "{}", format!("{:spaces$}{buf}", ""));
}

fn emit_inst(asm: &mut String, op: &str, args: &str) {
    let mut spaces = 8;
    if args.is_empty() {
        spaces = 0;
    }

    emit_line(
        asm,
        &format!("{:<spaces$}{}", op, args),
        IndentLevel::FunctionBody,
    );
}

fn emit_dir(asm: &mut String, dir: &str) {
    emit_line(asm, dir, IndentLevel::Top);
}

fn emit_label(asm: &mut String, label: &str) {
    emit_line(asm, label, IndentLevel::SectionBody);
}

fn emit_block_inst(asm: &mut String, op: &str, args: &str) {
    let mut spaces = 8;
    if args.is_empty() {
        spaces = 0;
    }

    emit_line(
        asm,
        &format!("{:<spaces$}{}", op, args),
        IndentLevel::BlockBody,
    );
}

fn emit_win64_call(asm: &mut String, name: &str, args: &[Arg]) {
    const ARG_REGS: [&str; 4] = ["rcx", "rdx", "r8", "r9"];
    for (i, arg) in args.iter().enumerate() {
        match arg {
            Arg::Reg(reg) => {
                if i >= 4 {
                    let stack_slot = 32 + (i - 4) * 8;
                    emit_inst(asm, "mov", &format!("[rsp + {}], {}", stack_slot, reg));
                } else {
                    if *reg == ARG_REGS[i] {
                        continue;
                    }
                    emit_inst(asm, "mov", &format!("{}, {}", ARG_REGS[i], reg));
                }
            }
            Arg::Imm(imm) => {
                if i >= 4 {
                    let stack_slot = 32 + (i - 4) * 8;
                    emit_inst(
                        asm,
                        "mov",
                        &format!("qword [rsp + {}], {}", stack_slot, imm),
                    );
                } else {
                    emit_inst(asm, "mov", &format!("{}, {}", ARG_REGS[i], imm));
                }
            }
            Arg::StackAddr(offset) => {
                if i >= 4 {
                    let stack_slot = 32 + (i - 4) * 8;
                    emit_inst(asm, "lea", &format!("rax, [rsp + {}]", offset));
                    emit_inst(asm, "mov", &format!("[rsp + {}], rax", stack_slot));
                } else {
                    emit_inst(asm, "lea", &format!("{}, [rsp + {}]", ARG_REGS[i], offset));
                }
            }
        }
    }
    emit_inst(asm, "call", name);
}

pub fn gen_expr(expr: &Expr, asm: &mut String) {
    match &expr.kind {
        ExprKind::IntLit(val) => {
            emit_inst(asm, "mov", &format!("rax, {}", val));
            emit_inst(asm, "push", "rax");
        }

        ExprKind::FloatLit(val) => {
            emit_inst(asm, "mov", &format!("rax, {}", val.to_bits()));
            emit_inst(asm, "movq", "xmm0, rax");
            emit_inst(asm, "sub", "rsp, 8");
            emit_inst(asm, "movsd", "[rsp], xmm0");
        }
        ExprKind::BinOp(lhs, rhs, op_kind) => {
            gen_expr(lhs, asm);
            gen_expr(rhs, asm);
            if lhs.ty == Type::Int {
                emit_inst(asm, "pop", "rbx");
                emit_inst(asm, "pop", "rax");
            }
            if lhs.ty == Type::Float {
                emit_inst(asm, "movsd", "xmm1, [rsp]");
                emit_inst(asm, "add", "rsp, 8");
                emit_inst(asm, "movsd", "xmm0, [rsp]");
            }
            match op_kind {
                OpKind::Add => {
                    if lhs.ty == Type::Int {
                        emit_inst(asm, "add", "rax, rbx");
                    }
                    if lhs.ty == Type::Float {
                        emit_inst(asm, "addsd", "xmm0, xmm1");
                    }
                }
                OpKind::Sub => {
                    if lhs.ty == Type::Int {
                        emit_inst(asm, "sub", "rax, rbx");
                    }
                    if lhs.ty == Type::Float {
                        emit_inst(asm, "subsd", "xmm0, xmm1");
                    }
                }

                OpKind::Mul => {
                    if lhs.ty == Type::Int {
                        emit_inst(asm, "imul", "rax, rbx");
                    }
                    if lhs.ty == Type::Float {
                        emit_inst(asm, "mulsd", "xmm0, xmm1");
                    }
                }

                OpKind::Div => {
                    if lhs.ty == Type::Int {
                        // TODO: Look at cqo
                        emit_inst(asm, "cqo", "");
                        emit_inst(asm, "idiv", "rbx");
                    }
                    if lhs.ty == Type::Float {
                        emit_inst(asm, "divsd", "xmm0, xmm1");
                    }
                }

                _other => {
                    todo!()
                }
            }
            if lhs.ty == Type::Int {
                emit_inst(asm, "push", "rax");
            }

            if lhs.ty == Type::Float {
                emit_inst(asm, "sub", "rsp, 8");
                emit_inst(asm, "movsd", "[rsp], xmm0");
            }
        }
        ExprKind::Error => todo!(),
        ExprKind::FunCall(_, exprs) => todo!(),
    }
}

pub fn codegen(stmts: Vec<Stmt>) -> Option<String> {
    let mut externs: BTreeSet<String> = BTreeSet::new();
    if stmts.iter().any(|s| matches!(s.kind, StmtKind::Error)) {
        return None;
    }
    let mut asm = String::new();
    emit_dir(&mut asm, "; Generated by LeiLang (Target: win64)");
    emit_dir(&mut asm, "bits 64");
    emit_dir(&mut asm, "default rel");
    emit!(asm);
    emit_dir(&mut asm, "; TODO: dynamic extern symbols");
    externs.insert("ExitProcess".to_string());
    // TODO: Implement dynamic extern generator
    emit_dir(&mut asm, "section .text");
    emit_label(&mut asm, "global mainCRTStartup");
    emit!(asm);
    emit_label(&mut asm, "mainCRTStartup:");
    let shadow_space = 32; // Win64 ABI: 4 * 8 Byte für callee
    let fifth_arg = 8; // 5. Parameter von WriteFile ([rsp + 32])
    emit_inst(
        &mut asm,
        "sub",
        &format!("rsp, {}", shadow_space + fifth_arg),
    );
    for stmt in &stmts {
        match &stmt.kind {
            StmtKind::Error => {
                return None;
            }
            StmtKind::Return(expr) => match expr {
                None => {
                    emit_win64_call(&mut asm, "ExitProcess", &[Arg::Imm(0)]);
                    break;
                }

                Some(expr) => {
                    gen_expr(expr, &mut asm);
                    match &expr.ty {
                        Type::Float => {
                            emit_inst(&mut asm, "movsd", "xmm0, [rsp]");
                            emit_inst(&mut asm, "add", "rsp, 8");
                            emit_inst(&mut asm, "cvttsd2si", "rcx, xmm0");
                        }
                        _other => {
                            emit_inst(&mut asm, "pop", "rcx");
                        }
                    }
                    emit_win64_call(&mut asm, "ExitProcess", &[Arg::Reg("rcx")]);
                }
            },
            StmtKind::ExprStmt(expr) => match &expr.kind {
                ExprKind::FunCall(name, exprs) => match name.as_str() {
                    "print" | "println" => {
                        let shadow_space = 32; // Win64 ABI: 4 * 8 Byte für callee
                        let fifth_arg = 8; // 5. Parameter von WriteFile ([rsp + 32])
                        let written_slot = 8; // Speicherplatz für bytesWritten ([rsp + 40])
                        let buf_size = 32; // Platz für i64-Ziffern + Vorzeichen (mind. 21 Byte, auf 16er-Block aufgerundet)

                        let stack_size = shadow_space + fifth_arg + written_slot + buf_size; // = 80
                        let written_offset = shadow_space + fifth_arg; // = 40
                        let buf_end_offset = stack_size - 1; // = 79

                        externs.insert("GetStdHandle".to_string());
                        externs.insert("WriteFile".to_string());

                        emit!(asm);

                        for (i, expr) in exprs.iter().enumerate() {
                            emit_inst(&mut asm, &format!("; --- Evaluate arg {} ---", i + 1), "");
                            gen_expr(expr, &mut asm);
                            emit!(asm);
                            emit_inst(&mut asm, "; --- Print Integer ---", "");
                            emit_inst(&mut asm, "pop", "rax");
                            emit_inst(&mut asm, "sub", &format!("rsp, {}", stack_size));
                            emit_inst(&mut asm, "lea", &format!("rdi, [rsp + {}]", buf_end_offset));
                            emit_inst(&mut asm, "mov", "r10, rax");
                            emit_inst(&mut asm, "test", "r10, r10");
                            emit_inst(&mut asm, "jns", ".positive");
                            emit_block_inst(&mut asm, "neg", "rax");
                            emit!(asm);
                            emit_inst(&mut asm, ".positive:", "");
                            emit_inst(&mut asm, "mov", "rbx, 10");
                            emit!(asm);
                            emit_inst(&mut asm, ".loop:", "");
                            emit_block_inst(&mut asm, "xor", "rdx, rdx");
                            emit_block_inst(&mut asm, "div", "rbx");
                            emit_block_inst(&mut asm, "add", "dl, '0'");
                            emit_block_inst(&mut asm, "mov", "[rdi], dl");
                            emit_block_inst(&mut asm, "dec", "rdi");
                            emit_block_inst(&mut asm, "test", "rax, rax");
                            emit_block_inst(&mut asm, "jnz", ".loop");
                            emit!(asm);
                            emit_inst(&mut asm, "test", "r10, r10");
                            emit_inst(&mut asm, "jns", ".skip_minus");
                            emit_block_inst(&mut asm, "mov", "byte [rdi], '-'");
                            emit_block_inst(&mut asm, "dec", "rdi");
                            emit!(asm);
                            emit_inst(&mut asm, ".skip_minus:", "");
                            emit_inst(&mut asm, "inc", "rdi");
                            emit_inst(&mut asm, "mov", "r12, rdi");

                            emit!(asm);
                            emit_win64_call(&mut asm, "GetStdHandle", &[Arg::Imm(-11)]);
                            emit!(asm);

                            emit_inst(&mut asm, "lea", &format!("r8, [rsp + {}]", stack_size));
                            emit_inst(&mut asm, "sub", "r8, r12");
                            emit_win64_call(
                                &mut asm,
                                "WriteFile",
                                &[
                                    Arg::Reg("rax"),
                                    Arg::Reg("rdi"),
                                    Arg::Reg("r8"),
                                    Arg::StackAddr(written_offset),
                                    Arg::Imm(0),
                                ],
                            );
                            emit!(asm);
                            emit_inst(&mut asm, "add", &format!("rsp, {}", stack_size));
                            emit!(asm);
                        }
                        if name == "println" {
                            emit_inst(&mut asm, "sub", "rsp, 48");
                            emit_inst(&mut asm, "mov", "byte [rsp + 40], 10");
                            emit_win64_call(&mut asm, "GetStdHandle", &[Arg::Imm(-11)]);
                            emit!(asm);
                            emit_win64_call(
                                &mut asm,
                                "WriteFile",
                                &[
                                    Arg::Reg("rax"),    // 1. Handle
                                    Arg::StackAddr(40), // Ponter auf \n rsp + 40
                                    Arg::Imm(1),        // Länge 1 Byte
                                    Arg::StackAddr(44), // Bytes writen rsp + 44
                                    Arg::Imm(0),
                                ],
                            );
                            emit_inst(&mut asm, "add", "rsp, 48");
                        }
                    }
                    other => {
                        log(
                            "ASM",
                            crate::logger::LogLevel::Warn,
                            format!("Warning {} not implemented", other),
                        );
                    }
                },

                _ => todo!(),
            },
        }
    }
    if !matches!(
        stmts.last(),
        Some(Stmt {
            kind: StmtKind::Return(_),
            ..
        })
    ) {
        emit_win64_call(&mut asm, "ExitProcess", &[Arg::Imm(0)]);
    }

    let mut extern_lines: String = externs.iter().map(|s| format!("extern {}\n", s)).collect();
    if extern_lines.is_empty() {
        extern_lines = "".to_string();
    }
    asm = asm.replace("; TODO: dynamic extern symbols", &extern_lines);

    Some(asm)
}
