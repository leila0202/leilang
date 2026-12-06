use crate::parser::{ExprKind, Stmt, StmtKind};
use std::io::Write;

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

                Some(expr) => match expr.kind {
                    ExprKind::IntLit(val) => {
                        writeln!(code, "mov rcx, {}", val).unwrap();
                        writeln!(code, "call ExitProcess").unwrap();
                        break;
                    }
                    _ => {
                        todo!()
                    }
                },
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
