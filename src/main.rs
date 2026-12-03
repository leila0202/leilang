use std::env;
use std::fs::read_to_string;
use std::process::exit;
use leilang::tokenizer::*;


fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() <= 1 {
        eprintln!("\x1b[33mInfo:\x1b[0m No input file was provided.");
        exit(-1);
    }
    let filepath = &args[1].replace("\\", "/");
    let content = read_to_string(filepath).unwrap();
    let content = content.trim();
    let mut lexer = Lexer {
        iter: content.chars().peekable(),
        col: 1,
        row: 1,
    };
    //let lexer = &mut raw_lexer;

    loop {
        let token = token_next(&mut lexer, filepath);
        match token.kind {
            TokenKind::Eof => {
                break;
            }
            _ => {
                println!(
                    "{:?} located at {}:{}:{}",
                    token.kind, filepath, token.row, token.col
                );
            }
        }
    }
}
