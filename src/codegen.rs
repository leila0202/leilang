use crate::{
    parser::{Expr, ExprKind, Stmt, StmtKind},
    tokenizer::OpKind,
};
use std::io::Write;

pub fn gen_expr(expr: &Expr, asm: &mut Vec<u8>) {
    match &expr.kind {
        ExprKind::IntLit(val) => {
            writeln!(asm, "mov rax, {}", val).unwrap();
            writeln!(asm, "push rax").unwrap();
        }
        ExprKind::BinOp(lhs, rhs, op_kind) => {
            gen_expr(lhs, asm);
            gen_expr(rhs, asm);
            writeln!(asm, "pop rbx").unwrap();
            writeln!(asm, "pop rax").unwrap();
            match op_kind {
                OpKind::Add => {
                    writeln!(asm, "add rax, rbx").unwrap();
                }
                OpKind::Sub => {
                    writeln!(asm, "sub rax, rbx").unwrap();
                }

                other => {
                    todo!()
                }
            }

            writeln!(asm, "push rax").unwrap();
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
                    writeln!(code, "pop rcx").unwrap();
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
