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
        ExprKind::FunCall(_, exprs) => todo!(),
    }
}

pub fn codegen(stmts: Vec<Stmt>) -> Option<String> {
    if stmts.iter().any(|s| matches!(s.kind, StmtKind::Error)) {
        return None;
    }
    let mut code = Vec::new();
    writeln!(code, "default rel").unwrap();
    writeln!(code, "section .text").unwrap();
    writeln!(code, "global mainCRTStartup").unwrap();
    writeln!(code, "extern __imp_ExitProcess").unwrap();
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
                    writeln!(code, "call [rel __imp_ExitProcess]").unwrap();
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
            StmtKind::ExprStmt(expr) => match &expr.kind {
                ExprKind::FunCall(name, exprs) => match name.as_str() {
                    "print" => {
                        writeln!(code, "extern __imp_GetStdHandle").unwrap();
                        writeln!(code, "extern __imp_WriteFile").unwrap();

                        for expr in exprs {
                            gen_expr(expr, &mut code);
                            writeln!(code, "pop rax").unwrap();
                            writeln!(code, "sub rsp, 80").unwrap();
                            writeln!(code, "lea rdi, [rsp + 79]").unwrap();
                            writeln!(code, "mov rcx, 0").unwrap();
                            writeln!(code, "mov r10, rax").unwrap();
                            writeln!(code, "test r10, r10").unwrap();
                            writeln!(code, "jns .positive").unwrap();
                            writeln!(code, "neg rax").unwrap();
                            writeln!(code, ".positive:").unwrap();
                            writeln!(code, "mov rbx, 10").unwrap();
                            writeln!(code, ".loop:").unwrap();
                            writeln!(code, "xor rdx, rdx").unwrap();
                            writeln!(code, "div rbx").unwrap();
                            writeln!(code, "add dl, '0'").unwrap();
                            writeln!(code, "mov [rdi], dl").unwrap();
                            writeln!(code, "dec rdi").unwrap();
                            writeln!(code, "test rax, rax").unwrap();
                            writeln!(code, "jnz .loop").unwrap();
                            writeln!(code, "test r10, r10").unwrap();
                            writeln!(code, "jns .skip_minus").unwrap();
                            writeln!(code, "mov byte [rdi], '-'").unwrap();
                            writeln!(code, "dec rdi").unwrap();
                            writeln!(code, ".skip_minus:").unwrap();
                            writeln!(code, "inc rdi").unwrap();
                            writeln!(code, "mov ecx, -11").unwrap();
                            writeln!(code, "mov r12, rdi").unwrap();
                            writeln!(code, "call [rel __imp_GetStdHandle]").unwrap();
                            writeln!(code, "lea r8, [rsp + 80]").unwrap();
                            writeln!(code, "sub r8, r12").unwrap();
                            writeln!(code, "mov rcx, rax").unwrap();
                            writeln!(code, "mov rdx, rdi").unwrap();
                            writeln!(code, "lea r9, [rsp + 40]").unwrap();
                            writeln!(code, "mov qword [rsp + 32], 0").unwrap();
                            writeln!(code, "call [rel __imp_WriteFile]").unwrap();
                            writeln!(code, "add rsp, 80").unwrap();
                        }
                    }
                    _ => {
                        todo!()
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
        writeln!(code, "mov rcx, 0").unwrap();
        writeln!(code, "call [rel __imp_ExitProcess]").unwrap();
    }

    Some(String::from_utf8(code).unwrap())
}
