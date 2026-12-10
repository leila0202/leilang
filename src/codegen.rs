use crate::{
    parser::{Expr, ExprKind, Stmt, StmtKind, Type},
    tokenizer::OpKind,
};
use std::io::Write;

pub fn gen_expr(expr: &Expr, asm: &mut Vec<u8>) {
    match &expr.kind {
        ExprKind::IntLit(val) => {
            writeln!(asm, "mov rax, {}", val).unwrap();
            writeln!(asm, "push rax").unwrap();
        }

        ExprKind::FloatLit(val) => {
            writeln!(asm, "mov rax, {}", val.to_bits()).unwrap();
            writeln!(asm, "movq xmm0, rax").unwrap();
            writeln!(asm, "sub rsp, 8").unwrap();
            writeln!(asm, "movsd [rsp], xmm0").unwrap();
        }
        ExprKind::BinOp(lhs, rhs, op_kind) => {
            gen_expr(lhs, asm);
            gen_expr(rhs, asm);
            if lhs.ty == Type::Int {
                writeln!(asm, "pop rbx").unwrap();
                writeln!(asm, "pop rax").unwrap();
            }
            if lhs.ty == Type::Float {
                writeln!(asm, "movsd xmm1, [rsp]").unwrap();
                writeln!(asm, "add rsp, 8").unwrap();
                writeln!(asm, "movsd xmm0, [rsp]").unwrap();
                writeln!(asm, "add rsp, 8").unwrap();
            }
            match op_kind {
                OpKind::Add => {
                    if lhs.ty == Type::Int {
                        writeln!(asm, "add rax, rbx").unwrap();
                    }
                    if lhs.ty == Type::Float {
                        writeln!(asm, "addsd xmm0, xmm1").unwrap();
                    }
                }
                OpKind::Sub => {
                    if lhs.ty == Type::Int {
                        writeln!(asm, "sub rax, rbx").unwrap();
                    }
                    if lhs.ty == Type::Float {
                        writeln!(asm, "subsd xmm0, xmm1").unwrap();
                    }
                }

                OpKind::Mul => {
                    if lhs.ty == Type::Int {
                        writeln!(asm, "imul rax, rbx").unwrap();
                    }
                    if lhs.ty == Type::Float {
                        writeln!(asm, "mulsd xmm0, xmm1").unwrap();
                    }
                }

                OpKind::Div => {
                    if lhs.ty == Type::Int {
                        writeln!(asm, "cqo").unwrap();
                        writeln!(asm, "idiv rbx").unwrap();
                    }
                    if lhs.ty == Type::Float {
                        writeln!(asm, "divsd xmm0, xmm1").unwrap();
                    }
                }

                _other => {
                    todo!()
                }
            }
            if lhs.ty == Type::Int {
                writeln!(asm, "push rax").unwrap();
            }

            if lhs.ty == Type::Float {
                writeln!(asm, "sub rsp, 8").unwrap();
                writeln!(asm, "movsd [rsp], xmm0").unwrap();
            }
        }
        ExprKind::Error => todo!(),
    }
}

pub fn codegen(stmts: Vec<Stmt>) -> Option<String> {
    if stmts.iter().any(|s| matches!(s.kind, StmtKind::Error)) {
        return None;
    }
    let mut code = Vec::new();
    writeln!(code, "section .text").unwrap();
    writeln!(code, "global mainCRTStartup").unwrap();
    writeln!(code, "extern ExitProcess").unwrap();
    writeln!(code, "mainCRTStartup: ").unwrap();
    writeln!(code, "sub rsp, 40").unwrap();
    for stmt in &stmts {
        match &stmt.kind {
            StmtKind::Error => {
                return None;
            }
            StmtKind::Return(expr) => match expr {
                None => {
                    writeln!(code, "mov rcx, 0").unwrap();
                    writeln!(code, "call ExitProcess").unwrap();
                    break;
                }

                Some(expr) => {
                    gen_expr(expr, &mut code);
                    match &expr.ty {
                        Type::Float => {
                            if expr.ty == Type::Float {
                                writeln!(code, "movsd xmm0, [rsp]").unwrap();
                                writeln!(code, "add rsp, 8").unwrap();
                                writeln!(code, "cvttsd2si rcx, xmm0").unwrap();
                            }
                        }
                        _other => {
                            writeln!(code, "pop rcx").unwrap();
                        }
                    }

                    writeln!(code, "call ExitProcess").unwrap();
                }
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
        writeln!(code, "mov rcx, 0").unwrap();
        writeln!(code, "call ExitProcess").unwrap();
    }

    Some(String::from_utf8(code).unwrap())
}
