// return 0

use std::path::Path;

use crate::{
    logger::{LogLevel, log},
    tokenizer::{LitKind, OpKind, Token, TokenKind},
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Type {
    Int,
    Float,
    Unknown,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExprKind {
    IntLit(i64),
    FloatLit(f64),
    BinOp(Box<Expr>, Box<Expr>, OpKind),
    Error,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub ty: Type,
    pub row: usize,
    pub col: usize,
}
#[derive(Clone, Debug, PartialEq)]
pub enum StmtKind {
    Return(Option<Expr>),
    Error,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stmt {
    pub kind: StmtKind,
    pub row: usize,
    pub col: usize,
}

pub fn parse(tokens: Vec<Token>, filepath: &Path) -> Vec<Stmt> {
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
                TokenKind::Keyword(kw) => match kw {
                    val if val == "return" => {
                        parse_kw_return(filepath, &mut token_iter, &mut stmt);
                    }
                    _ => log(
                        "parser",
                        LogLevel::Error,
                        format!(
                            "{}:{}:{} Unknown Keywoard {}",
                            filepath.display(),
                            token.row,
                            token.col,
                            kw
                        ),
                    ),
                },

                other => {
                    log(
                        "parser",
                        LogLevel::Error,
                        format!(
                            "{}:{}:{} Unknown TokenKind in parser {:?}",
                            filepath.display(),
                            token.row,
                            token.col,
                            other
                        ),
                    );
                }
            }
            stmt.col = token.col;
            stmt.row = token.row;
        } else {
            break stmts;
        }
        stmts.push(stmt.clone());
    }
}

fn parse_kw_return(
    filepath: &Path,
    token_iter: &mut std::iter::Peekable<std::vec::IntoIter<Token>>,
    stmt: &mut Stmt,
) {
    match token_iter.peek() {
        None
        | Some(Token {
            kind: TokenKind::Eof,
            ..
        })
        | Some(Token {
            kind: TokenKind::Newline,
            ..
        }) => stmt.kind = StmtKind::Return(None),

        Some(_) => {
            let expr = parse_expr(filepath, token_iter);
            if expr.is_none() {
                stmt.kind = StmtKind::Error;
            } else {
                stmt.kind = StmtKind::Return(expr)
            }
        }
    }
}

fn parse_muldiv(
    filepath: &Path,
    token_iter: &mut std::iter::Peekable<std::vec::IntoIter<Token>>,
) -> Option<Expr> {
    let mut lhs = parse_primary(filepath, token_iter)?;
    while let Some(next_token) = token_iter.peek() {
        match next_token.kind {
            TokenKind::Op(ref op @ (OpKind::Mul | OpKind::Div)) => {
                let op = op.clone();
                token_iter.next();
                let rhs = parse_primary(filepath, token_iter)?;
                lhs = make_binop(filepath, lhs, rhs, op)?;
            }
            _ => break,
        }
    }
    Some(lhs)
}

fn parse_primary(
    filepath: &Path,
    token_iter: &mut std::iter::Peekable<std::vec::IntoIter<Token>>,
) -> Option<Expr> {
    let token = token_iter.next()?;
    match token.kind {
        TokenKind::Lit(LitKind::Int(val)) => Some(Expr {
            kind: ExprKind::IntLit(val),
            ty: Type::Int,
            row: token.row,
            col: token.col,
        }),

        TokenKind::Lit(LitKind::Float(val)) => Some(Expr {
            kind: ExprKind::FloatLit(val),
            ty: Type::Float,
            row: token.row,
            col: token.col,
        }),

        TokenKind::Lit(other) => {
            log(
                "parser",
                LogLevel::Error,
                format!(
                    "{}:{}:{} Unexpected Argument Literal {:?}",
                    filepath.display(),
                    token.row,
                    token.col,
                    other
                ),
            );
            None
        }

        TokenKind::Op(OpKind::Sub) => {
            let mut expr: Expr;
            let token = token_iter.peek().unwrap();
            match &token.kind {
                TokenKind::Lit(..) => {
                    expr = parse_primary(filepath, token_iter)?;
                    match &mut expr.kind {
                        ExprKind::IntLit(val) => *val = -*val,
                        ExprKind::FloatLit(val) => *val = -*val,
                        _ => {}
                    }
                    Some(expr)
                }
                _other => todo!(),
            }
        }
        other => {
            log(
                "parser",
                LogLevel::Error,
                format!(
                    "{}:{}:{} Unknown TokenKind for arg {:?}",
                    filepath.display(),
                    token.row,
                    token.col,
                    other
                ),
            );
            None
        }
    }
}

fn make_binop(filepath: &Path, lhs: Expr, rhs: Expr, op: OpKind) -> Option<Expr> {
    let row = lhs.row;
    let col = lhs.col;
    if lhs.ty != rhs.ty {
        log(
            "parser",
            LogLevel::Error,
            format!(
                "{}:{}:{} Mixed float and Int Literals",
                filepath.display(),
                row,
                col
            ),
        );
        return None;
    }
    let ty = lhs.ty;
    Some(Expr {
        kind: ExprKind::BinOp(Box::new(lhs), Box::new(rhs), op),
        ty,
        row,
        col,
    })
}

fn parse_expr(
    filepath: &Path,
    token_iter: &mut std::iter::Peekable<std::vec::IntoIter<Token>>,
) -> Option<Expr> {
    let mut lhs = parse_muldiv(filepath, token_iter)?;
    while let Some(next_token) = token_iter.peek() {
        match next_token.kind {
            TokenKind::Op(ref op @ (OpKind::Add | OpKind::Sub)) => {
                let op = op.clone();
                token_iter.next();
                let rhs = parse_muldiv(filepath, token_iter)?;
                lhs = make_binop(filepath, lhs, rhs, op)?;
            }
            _ => break,
        }
    }
    Some(lhs)
}
