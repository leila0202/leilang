use leilang::parser::*;
use leilang::tokenizer::*;
use std::env;
use std::fs::read_to_string;
use std::process::exit;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() <= 1 {
        eprintln!("\x1b[33mInfo:\x1b[0m No input file was provided.");
        exit(-1);
    }
    let filepath = &args[1].replace("\\", "/");
    let content = read_to_string(filepath).unwrap();
    let content = content.trim();
    let lexer = Lexer {
        iter: content.chars().peekable(),
        col: 1,
        row: 1,
    };

    let tokens = tokenize(lexer, filepath);

    println!("parsed: {:?}", parse(tokens, filepath));
}
