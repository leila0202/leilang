use std::path::Path;

use crate::logger::{LogLevel, log};

#[derive(Debug, PartialEq, Clone)]
pub enum OpKind {
    Assign,
    Add,
    AddAssign,
    Sub,
    SubAssign,
    Mul,
    MulAssign,
    Div,
    DivAssign,
    Eq,
    Neq,
    Neg,
    Gt,
    Lt,
    Ge,
    Le,
}

#[derive(Debug, PartialEq, Clone)]
pub enum LitKind {
    Int(i64),
    Float(f64),
    Char(char),
    String(String),
}

#[derive(Debug, PartialEq, Clone)]
pub enum TokenKind {
    Eof,
    Error,
    Unknown(String),
    Op(OpKind),
    Lit(LitKind),
    Comma,
    Ident(String),
    Space,
    Keyword(String),
    Newline,
    OParen,
    CParen,
    OCurly,
    CCurly,
    OSquare,
    CSquare,
    Quote,
    DQuote,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub row: usize,
    pub col: usize,
}

pub struct Lexer<'a> {
    pub iter: std::iter::Peekable<std::str::Chars<'a>>,
    pub col: usize,
    pub row: usize,
}

pub const KEYWORDS: &[&str] = &[
    "int", "float", "if", "while", "for", "return", "char", "string",
];

pub fn tokenize(mut lexer: Lexer, filepath: &Path) -> Vec<Token> {
    let mut tokens = vec![];
    loop {
        let token = token_next(&mut lexer, filepath);

        let is_eof = token.kind == TokenKind::Eof;
        tokens.push(token);
        if is_eof {
            break;
        }
    }
    tokens
}

fn lex_number(
    lexer: &mut Lexer,
    filepath: &Path,
    row_old: usize,
    col_old: usize,
    c: char,
) -> TokenKind {
    let mut is_float = false;
    let mut dot_count = 0;
    let mut final_digit;
    final_digit = c.to_string();
    while let Some(digit) = lexer.iter.peek() {
        if !digit.is_ascii_digit() {
            if digit == &'.' {
                is_float = true;
                dot_count += 1;
            } else {
                break;
            }
        }

        if dot_count > 1 {
            log(
                "tokenizer",
                LogLevel::Error,
                format!(
                    "{}:{}:{} wrong formated float {}",
                    filepath.display(),
                    row_old,
                    col_old + final_digit.len() - 1,
                    final_digit
                ),
            );
            lexer.iter.next();
            lexer.col += final_digit.len() - 1;
            return TokenKind::Error;
        }

        final_digit += &digit.to_string();

        lexer.iter.next();
    }
    lexer.col += final_digit.len() - 1;

    let mut digit_kind = LitKind::Float(final_digit.parse::<f64>().unwrap());

    if !is_float {
        digit_kind = LitKind::Int(final_digit.parse::<i64>().unwrap());
    }
    TokenKind::Lit(digit_kind)
}

pub fn token_next(lexer: &mut Lexer, filepath: &Path) -> Token {
    let row_old = lexer.row;
    let col_old = lexer.col;

    if let Some(c) = lexer.iter.next() {
        lexer.col += 1;
        let kind = match c {
            ' ' | '\r' => return token_next(lexer, filepath),

            ',' => TokenKind::Comma,

            '"' => TokenKind::DQuote,

            '\'' => TokenKind::Quote,

            '(' => TokenKind::OParen,

            ')' => TokenKind::CParen,

            '{' => TokenKind::OCurly,

            '}' => TokenKind::CCurly,

            '[' => TokenKind::OSquare,

            ']' => TokenKind::CSquare,

            '\n' => {
                lexer.row += 1;
                lexer.col = 1;
                TokenKind::Newline
            }

            '<' => {
                if lexer.iter.peek() == Some(&'=') {
                    lexer.iter.next();
                    lexer.col += 1;
                    TokenKind::Op(OpKind::Le)
                } else {
                    TokenKind::Op(OpKind::Lt)
                }
            }

            '>' => {
                if lexer.iter.peek() == Some(&'=') {
                    lexer.iter.next();
                    lexer.col += 1;
                    TokenKind::Op(OpKind::Ge)
                } else {
                    TokenKind::Op(OpKind::Gt)
                }
            }

            '!' => {
                if lexer.iter.peek() == Some(&'=') {
                    lexer.iter.next();
                    lexer.col += 1;
                    TokenKind::Op(OpKind::Neq)
                } else {
                    TokenKind::Op(OpKind::Neg)
                }
            }

            '=' => {
                if lexer.iter.peek() == Some(&'=') {
                    lexer.iter.next();
                    lexer.col += 1;
                    TokenKind::Op(OpKind::Eq)
                } else {
                    TokenKind::Op(OpKind::Assign)
                }
            }

            '+' => {
                if lexer.iter.peek() == Some(&'=') {
                    lexer.iter.next();
                    lexer.col += 1;
                    TokenKind::Op(OpKind::AddAssign)
                } else {
                    TokenKind::Op(OpKind::Add)
                }
            }

            '-' => {
                if lexer.iter.peek() == Some(&'=') {
                    lexer.iter.next();
                    lexer.col += 1;
                    TokenKind::Op(OpKind::SubAssign)
                } else {
                    TokenKind::Op(OpKind::Sub)
                }
            }

            '*' => {
                if lexer.iter.peek() == Some(&'=') {
                    lexer.iter.next();
                    lexer.col += 1;
                    TokenKind::Op(OpKind::MulAssign)
                } else {
                    TokenKind::Op(OpKind::Mul)
                }
            }

            '/' => {
                if lexer.iter.peek() == Some(&'=') {
                    lexer.iter.next();
                    lexer.col += 1;
                    TokenKind::Op(OpKind::DivAssign)
                } else {
                    TokenKind::Op(OpKind::Div)
                }
            }

            '0'..='9' => lex_number(lexer, filepath, row_old, col_old, c),

            'A'..='Z' | 'a'..='z' | '_' => {
                let mut final_char;
                final_char = c.to_string();

                while let Some(char) = lexer.iter.peek() {
                    if !char.is_alphanumeric() && char != &'_' {
                        break;
                    }
                    final_char += &char.to_string();
                    lexer.iter.next();
                }

                lexer.col += final_char.len() - 1;
                if KEYWORDS.contains(&final_char.as_str()) {
                    TokenKind::Keyword(final_char)
                } else {
                    TokenKind::Ident(final_char)
                }
            }
            _ => TokenKind::Unknown(c.to_string()),
        };
        Token {
            kind,
            row: row_old,
            col: col_old,
        }
    } else {
        Token {
            kind: TokenKind::Eof,
            row: row_old,
            col: col_old,
        }
    }
}
