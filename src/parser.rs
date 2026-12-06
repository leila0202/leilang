// return 0

use crate::tokenizer::{LitKind, Token, TokenKind};

#[derive(Clone, Debug, PartialEq)]
pub enum ExprKind {
    IntLit(i64),
}
#[derive(Clone, Debug, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub row: usize,
    pub col: usize,
}
#[derive(Clone, Debug, PartialEq)]
pub enum StmtKind {
    Return(Expr),
    Error,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stmt {
    pub kind: StmtKind,
    pub row: usize,
    pub col: usize,
}

pub fn parse(tokens: Vec<Token>, filepath: &String) -> Vec<Stmt> {
    let mut token_iter = tokens.into_iter().peekable();
    let mut stmts: Vec<Stmt> = vec![];

    loop {
        let mut stmt: Stmt = Stmt {
            kind: StmtKind::Error,
            row: 0,
            col: 0,
        };
        if let Some(token) = token_iter.next() {
            match token.kind {
                TokenKind::Eof => break stmts,
                TokenKind::Newline => continue,
                TokenKind::Keyword(kw) => {
                    if kw != "return" {
                        eprintln!(
                            "\x1b[31mError:\x1b[0m {}:{}:{} Unknown Keyword {}",
                            filepath, token.row, token.col, kw
                        );
                    } else {
                        match token_iter.peek() {
                            None
                            | Some(Token {
                                kind: TokenKind::Eof,
                                ..
                            })
                            | Some(Token {
                                kind: TokenKind::Newline,
                                ..
                            }) => {
                                eprintln!(
                                    "\x1b[31mError:\x1b[0m {}:{}:{} Expected an Argument but got Nothing",
                                    filepath, token.row, token.col
                                );
                            }

                            Some(arg) => match &arg.kind {
                                TokenKind::Lit(lit_kind) => {
                                    match lit_kind {
                                        LitKind::Int(val) => {
                                            stmt.kind = StmtKind::Return(Expr {
                                                kind: ExprKind::IntLit(*val),
                                                row: arg.row,
                                                col: arg.col,
                                            });
                                        }
                                        other => {
                                            eprintln!(
                                                "\x1b[31mError:\x1b[0m {}:{}:{} Unexpected Argument Literal {:?}",
                                                filepath, arg.row, arg.col, other
                                            );
                                        }
                                    }
                                    token_iter.next();
                                }

                                other => {
                                    eprintln!(
                                        "\x1b[31mError:\x1b[0m {}:{}:{} Unknown TokenKind for arg {:?}",
                                        filepath, arg.row, arg.col, other
                                    );
                                }
                            },
                        }
                    }
                }

                other => {
                    eprintln!(
                        "\x1b[31mError:\x1b[0m {}:{}:{} Unknown TokenKind in parser {:?}",
                        filepath, token.row, token.col, other
                    );
                }
            }
            stmt.col = token.col;
            stmt.row = token.row;
        }
        stmts.push(stmt.clone());
    }
}
