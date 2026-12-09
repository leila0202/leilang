use std::env;
use std::fmt::Write;
use std::fs::read_dir;
use std::fs::read_to_string;
use std::fs::write;
use std::iter::zip;
use std::path::Path;
use std::path::PathBuf;
use std::process::ExitCode;

use leilang::codegen::codegen;
use leilang::parser::*;
use leilang::tokenizer::*;

macro_rules! base_path {
    () => {
        "./tests"
    };
}

macro_rules! src_path {
    () => {
        "inputs"
    };
}

macro_rules! expected_path {
    () => {
        "expected"
    };
}

const INPUT_PATH: &str = concat!(base_path!(), "/", src_path!());

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let mut update = false;
    let mut stage = "all".to_owned();
    let mut filter: String = String::new();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--update" | "-u" => {
                update = true;
            }

            "--stage" | "-s" => match args.next() {
                Some(s) if s == "lexer" || s == "parser" || s == "all" || s == "codegen" => {
                    stage = s;
                }

                _ => {
                    eprintln!("Error: No or invalid stage was provided!");
                    return ExitCode::FAILURE;
                }
            },

            other => {
                if other.starts_with("-") {
                    eprintln!("Error: Unknown Flag {}", other);
                    return ExitCode::FAILURE;
                } else {
                    filter = other.to_owned();
                }
            }
        }
    }
    let mut failed_tests: Vec<String> = vec![];
    let mut result: String = String::new();
    let mut fail = false;
    let mut stages: Vec<String> = vec![];
    if stage == "all" {
        stages.push("lexer".to_owned());
        stages.push("parser".to_owned());
        stages.push("codegen".to_owned());
    } else {
        stages.push(stage);
    }
    for stage in &stages {
        println!("--------------{}-----------------", stage);
        for file in read_dir(Path::new(INPUT_PATH)).unwrap() {
            let mut filepath = file.unwrap().path();
            if !filter.is_empty() {
                filepath.set_file_name(&filter);
                filepath.set_extension("lei");
            }

            failed_tests.push(format!(
                "-----------------Testcase {} ({})----------------",
                filepath.file_name().unwrap().display(),
                stage
            ));

            let found = filepath.try_exists();
            if !found.unwrap() {
                fail = true;
                failed_tests.push(format!("Error: {} is not a valid file", filepath.display()));
                break;
            }

            let mut expected_path = PathBuf::from(filepath.to_string_lossy().replace(
                src_path!(),
                &format!("{}/{}", stage.clone(), expected_path!()),
            ));

            expected_path.set_extension("expected");

            if filepath.extension().unwrap().to_str() != Some("lei") {
                continue;
            }
            //let filepath = filepath.clone().into_string().unwrap().replace("\\", "/");
            filepath = PathBuf::from(filepath.to_str().unwrap().replace("\\", "/"));

            let mut content = read_to_string(&filepath).unwrap();
            content = content.trim().to_owned();
            let lexer = Lexer {
                iter: content.chars().peekable(),
                col: 1,
                row: 1,
            };

            let tokens = tokenize(lexer, &filepath);

            if stage == "lexer" {
                for token in &tokens {
                    writeln!(
                        result,
                        "{:?} located at {}:{}:{}",
                        token.kind,
                        filepath.display(),
                        token.row,
                        token.col
                    )
                    .unwrap();
                }
            }
            let mut stmts: Vec<Stmt> = vec![];

            if stage == "parser" {
                stmts = parse(tokens.clone(), &filepath);
                for stmt in stmts {
                    writeln!(
                        result,
                        "{:?} located at {}:{}:{}",
                        stmt.kind,
                        filepath.display(),
                        stmt.row,
                        stmt.col
                    )
                    .unwrap();
                }
            }
            let code;
            if stage == "codegen" {
                stmts = parse(tokens.clone(), &filepath);
                code = codegen(stmts.clone()).unwrap_or_else(|| "Error".to_owned());
                let _ = writeln!(result, "{}", code);
            }

            let expected_path = expected_path.into_string().unwrap().replace("\\", "/");
            if !Path::new(&expected_path).exists() || update {
                println!("INFO: Updating {}", expected_path);
                write(&expected_path, &result).unwrap();
            }
            let expected = read_to_string(&expected_path).unwrap();
            let mut err_msg: Vec<String> = vec![];

            if result != expected {
                fail = true;
                let lines = zip(result.lines(), expected.lines());
                let mut i = 0;
                for (a, b) in lines {
                    i += 1;
                    if a != b {
                        err_msg.push(format!(
                        "\n\x1b[31mError:\x1b[0m {}:{}:{} expected: \n \"{}\" but got \n \"{}\"\n",
                        expected_path, i, 1, b, a
                    ));
                    }
                }
                if result.lines().count() > expected.lines().count() {
                    for line in result.lines().skip(expected.lines().count()) {
                        i += 1;
                        err_msg.push(format!(
                        "\n\x1b[31mError:\x1b[0m {}:{}:{} expected: \n nothing but got \n \"{}\"\n",
                        expected_path, i, 1, line
                    ));
                    }
                } else if expected.lines().count() > result.lines().count() {
                    for line in expected.lines().skip(result.lines().count()) {
                        i += 1;
                        err_msg.push(format!(
                        "\n\x1b[31mError:\x1b[0m {}:{}:{} expected: \n \"{}\" but got \n nothing\n",
                        expected_path, i, 1, line
                    ));
                    }
                }
                failed_tests.append(&mut err_msg);
            } else {
                failed_tests.push("Success".to_string());
            }

            result.clear();
            if !filter.is_empty() {
                break;
            }
        }
    }
    if !failed_tests.is_empty() {
        for test in failed_tests.iter() {
            eprintln!("{}", test);
        }
        if fail {
            ExitCode::FAILURE
        } else {
            ExitCode::SUCCESS
        }
    } else {
        ExitCode::SUCCESS
    }
}
