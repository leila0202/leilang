use leilang::codegen::codegen;
use leilang::parser::*;
use leilang::tokenizer::*;
use std::env;
use std::fs;
use std::fs::read_to_string;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::process::ExitCode;

fn usage(programname: &String) {
    println!("Usage:");
    println!("{} <input.lei> [-o output]", programname);
}

fn main() -> ExitCode {
    let mut args = env::args();
    let programname = args.next().unwrap();
    if args.len() < 1 {
        eprintln!(
            "\x1b[31mError:\x1b[0m No input file was provided {}.",
            args.len()
        );
        usage(&programname);
        return ExitCode::FAILURE;
    }

    let filepath = args.next().unwrap().replace("\\", "/");
    let mut output_path = PathBuf::new();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-o" => {
                output_path = match args.next() {
                    None => {
                        eprintln!("\x1b[31mError:\x1b[0m No output file was provided.");
                        usage(&programname);
                        return ExitCode::FAILURE;
                    }

                    Some(s) => PathBuf::from(s.to_owned()),
                }
            }
            other => {
                eprintln!("\x1b[31mError:\x1b[0m Unknown flag {}", other);
                usage(&programname);
                return ExitCode::FAILURE;
            }
        }
    }

    let found = Path::new(&filepath).try_exists();
    if !found.unwrap() {
        eprintln!("\x1b[31mError:\x1b[0m File: {} not found!", filepath);
        return ExitCode::FAILURE;
    }
    let content = read_to_string(&filepath).unwrap();
    let content = content.trim();
    let lexer = Lexer {
        iter: content.chars().peekable(),
        col: 1,
        row: 1,
    };

    let tokens = tokenize(lexer, &filepath);

    let stmts = parse(tokens, &filepath);
    let Some(asm) = codegen(stmts) else {
        return ExitCode::FAILURE;
    };
    if output_path.is_empty() {
        output_path = Path::new(&filepath).file_stem().unwrap().into();
    }

    let stem = PathBuf::from(output_path.file_stem().unwrap());
    let build_path = Path::new("./build");
    let asm_path = &build_path.join(stem.with_added_extension("asm"));
    let obj_path = &build_path.join(stem.with_added_extension("obj"));
    let exe_path = &build_path.join(stem.with_added_extension("exe"));

    let err = fs::create_dir_all("./build");
    if err.is_err() {
        eprintln!(
            "\x1b[31mError:\x1b[0m Could not Create Folder: ./build because {:?}!",
            err.err()
        );
        return ExitCode::FAILURE;
    }
    let err = fs::write(asm_path, asm);
    if err.is_err() {
        eprintln!(
            "\x1b[31mError:\x1b[0m Could not Write File: {} because {:?}!",
            filepath,
            err.err().unwrap()
        );
        return ExitCode::FAILURE;
    }

    println!("Generated {}", asm_path.display());
    let mut status;
    status = Command::new("nasm")
        .args(["-f", "win64"])
        .arg(asm_path)
        .arg("-o")
        .arg(obj_path)
        .status()
        .expect("process should execute successfully");

    if status.success() {
        println!("Generated {}", obj_path.display());
    } else {
        return ExitCode::FAILURE;
    }

    status = Command::new("ld")
        .arg(obj_path)
        .arg("-o")
        .arg(exe_path)
        .args(["-lkernel32", "-e", "mainCRTStartup"])
        .status()
        .expect("process should execute successfully");

    if status.success() {
        println!("Generated {}", exe_path.display());
    } else {
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
