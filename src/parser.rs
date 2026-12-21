// return 0

use std::path::Path;

use crate::{
    logger::{LogLevel, log},
    parser::StmtKind::ExprStmt,
    tokenizer::{LitKind, OpKind, Token, TokenKind},
};

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Type {
    Int,
    Float,
    #[default]
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub enum ExprKind {
    IntLit(i64),
    FloatLit(f64),
    BinOp(Box<Expr>, Box<Expr>, OpKind),
    FunCall(String, Vec<Expr>),
    #[default]
    Error,
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Expr {
    pub kind: ExprKind,
    pub ty: Type,
    pub row: usize,
    pub col: usize,
}
#[derive(Clone, Debug, PartialEq)]
pub enum StmtKind {
    Return(Option<Expr>),
    ExprStmt(Expr),
    Error,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stmt {
    pub kind: StmtKind,
    pub row: usize,
    pub col: usize,
}

fn parse_funcall(
    filepath: &Path,
    name: &str,
    row: usize,
    col: usize,
    token_iter: &mut std::iter::Peekable<std::vec::IntoIter<Token>>,
    stmt: &mut Stmt,
) {
    token_iter.next();
    let mut args: Vec<Expr> = vec![];
    loop {
        if let Some(token) = token_iter.peek() {
            match token.kind {
                TokenKind::Newline => {
                    token_iter.next();
                    continue;
                }

                TokenKind::CParen => {
                    token_iter.next();
                    break;
                }

                TokenKind::Eof => {
                    log(
                        "parser",
                        LogLevel::Error,
                        format!(
                            "{}:{}:{} Missing closing paren",
                            filepath.display(),
                            token.row,
                            token.col
                        ),
                    );
                    token_iter.next();
                    return;
                }
                TokenKind::Comma => {
                    println!("is comma");
                    token_iter.next();
                    let next = token_iter.peek();
                    if let Some(token) = next {
                        match token.kind {
                            TokenKind::Lit(_) | TokenKind::Ident(_) | TokenKind::Newline => {}
                            _ => {
                                log(
                                    "parser",
                                    LogLevel::Error,
                                    format!(
                                        "{}:{}:{} Expected Literal, Identifier or newline but got {:?}",
                                        filepath.display(),
                                        token.row,
                                        token.col,
                                        token.kind
                                    ),
                                );
                                return;
                            }
                        }
                    }
                    continue;
                }

                TokenKind::Lit(_) | TokenKind::Op(_) => {
                    let expr = parse_expr(filepath, token_iter);

                    if let Some(ref arg) = expr {
                        args.push(arg.clone());
                    } else {
                        stmt.kind = StmtKind::Error;
                        return;
                    }
                    if let Some(next) = token_iter.peek() {
                        match next.kind {
                            TokenKind::Newline => {
                                token_iter.next();
                                if let Some(next) = token_iter.peek() {
                                    match &next.kind {
                                        TokenKind::CParen | TokenKind::Comma | TokenKind::Op(_) => {
                                        }

                                        _ => {
                                            log(
                                                "parser",
                                                LogLevel::Error,
                                                format!(
                                                    "{}:{}:{} Expected closing Paren or comma or OP but got {:?}",
                                                    filepath.display(),
                                                    next.row,
                                                    next.col,
                                                    next.kind
                                                ),
                                            );
                                            return;
                                        }
                                    }
                                }
                            }

                            TokenKind::Comma | TokenKind::CParen | TokenKind::Op(_) => {}

                            _ => {
                                log(
                                    "parser",
                                    LogLevel::Error,
                                    format!(
                                        "{}:{}:{} Expected closing Paren or comma but got {:?}",
                                        filepath.display(),
                                        next.row,
                                        next.col,
                                        next.kind
                                    ),
                                );
                                return;
                            }
                        }
                    }
                }

                _ => {
                    log(
                        "parser",
                        LogLevel::Error,
                        format!(
                            "{}:{}:{} Unknown argument {:?}",
                            filepath.display(),
                            token.row,
                            token.col,
                            token.kind
                        ),
                    );
                }
            }
        }
    }
    let expr = Expr {
        kind: ExprKind::FunCall(name.to_owned(), args.clone()),
        ty: Type::Unknown,
        row,
        col,
    };

    stmt.kind = ExprStmt(expr);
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
                            "{}:{}:{} Unknown Keyword {}",
                            filepath.display(),
                            token.row,
                            token.col,
                            kw
                        ),
                    ),
                },

                TokenKind::Ident(ident) => {
                    if let Some(next) = token_iter.peek()
                        && next.kind == TokenKind::OParen
                    {
                        parse_funcall(
                            filepath,
                            &ident,
                            token.row,
                            token.col,
                            &mut token_iter,
                            &mut stmt,
                        );
                    }
                }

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
