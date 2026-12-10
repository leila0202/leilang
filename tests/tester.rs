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
use leilang::logger;
use leilang::logger::*;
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

fn check_snapshot(
    stage: &str,
    filepath: &Path,
    result: &mut String,
    captured: &str,
    failed_tests: &mut Vec<String>,
    update: bool,
    fail: &mut bool,
) {
    failed_tests.push(format_msg(
        "tester",
        &LogLevel::Info,
        format!(
            "{:-^80}",
            format!(
                "Testcase {} ({})",
                filepath.file_stem().unwrap().display(),
                stage
            )
        ),
    ));
    if !captured.is_empty() {
        failed_tests.push(captured.to_owned());
    }

    let mut expected_path = PathBuf::from(
        filepath
            .to_string_lossy()
            .replace(src_path!(), &format!("{}/{}", stage, expected_path!())),
    );

    expected_path.set_extension("expected");

    let expected_path = expected_path.into_string().unwrap().replace("\\", "/");
    if !Path::new(&expected_path).exists() || update {
        log(
            "tester",
            LogLevel::Info,
            format!("Updating {}", expected_path),
        );
        write(&expected_path, &result).unwrap();
    }
    let expected = read_to_string(&expected_path).unwrap();
    let mut err_msg: Vec<String> = vec![];

    if *result != expected {
        *fail = true;
        let lines = zip(result.lines(), expected.lines());
        let mut i = 0;
        for (a, b) in lines {
            i += 1;
            if a != b {
                err_msg.push(format_msg(
                    "tester",
                    &LogLevel::Error,
                    format!(
                        "{}:{}:{} expected: \n         \"{}\" but got \n         \"{}\"\n",
                        expected_path, i, 1, b, a
                    ),
                ));
            }
        }
        if result.lines().count() > expected.lines().count() {
            for line in result.lines().skip(expected.lines().count()) {
                i += 1;
                err_msg.push(format_msg(
                    "tester",
                    &LogLevel::Error,
                    format!(
                        "{}:{}:{} expected: \n         nothing but got \n         \"{}\"\n",
                        expected_path, i, 1, line,
                    ),
                ));
            }
        } else if expected.lines().count() > result.lines().count() {
            for line in expected.lines().skip(result.lines().count()) {
                i += 1;
                err_msg.push(format_msg(
                    "tester",
                    &LogLevel::Error,
                    format!(
                        "{}:{}:{} expected: \n         \"{}\" but got \n         nothing\n",
                        expected_path, i, 1, line,
                    ),
                ));
            }
        }
        failed_tests.append(&mut err_msg);
        failed_tests.push(format_msg("tester", &LogLevel::Error, "Testcase failed ❌"));
    } else {
        failed_tests.push(format_msg(
            "tester",
            &LogLevel::Success,
            "Testcase passed ✅",
        ));
    }
    result.clear();
}

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let mut update = false;
    let mut stage: Option<String> = None;
    let mut filter: String = String::new();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--update" | "-u" => {
                update = true;
            }

            "--stage" | "-s" => match args.next() {
                None => stage = Some("all".to_owned()),
                Some(s) if s == "lexer" || s == "parser" || s == "all" || s == "codegen" => {
                    stage = Some(s);
                }

                _ => {
                    log(
                        "tester",
                        LogLevel::Error,
                        "No or invalid stage was provided",
                    );
                    return ExitCode::FAILURE;
                }
            },

            other => {
                if other.starts_with("-") {
                    log(
                        "tester",
                        LogLevel::Error,
                        format!("Unknown Flag \"{}\"", other,),
                    );
                    return ExitCode::FAILURE;
                } else {
                    filter = other.to_owned();
                }
            }
        }
    }
    let mut failed_tests: Vec<String> = vec![];
    let stage = stage.unwrap_or_else(|| "all".to_owned()); // have to think about what the default should be
    let mut result: String = String::new();
    let mut fail = false;

    for file in read_dir(Path::new(INPUT_PATH)).unwrap() {
        let mut filepath = file.unwrap().path();
        if filepath.extension().and_then(|ext| ext.to_str()) != Some("lei") {
            continue;
        }
        if !filter.is_empty() {
            filepath.set_file_name(&filter);
            filepath.set_extension("lei");
        }

        let found = filepath.try_exists();
        filepath = PathBuf::from(filepath.to_str().unwrap().replace("\\", "/"));
        if !found.unwrap() {
            fail = true;
            failed_tests.push(format_msg(
                "tester",
                &LogLevel::Error,
                format!("{} is not a valid file", filepath.display()),
            ));
            break;
        }

        let mut content = read_to_string(&filepath).unwrap();
        content = content.trim().to_owned();
        let lexer = Lexer {
            iter: content.chars().peekable(),
            col: 1,
            row: 1,
        };

        logger::start_capture();
        let tokens = tokenize(lexer, &filepath);
        let lexer_logs = logger::take_captured();
        if stage == "lexer" || stage == "all" {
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
            check_snapshot(
                "lexer",
                filepath.as_path(),
                &mut result,
                &lexer_logs,
                &mut failed_tests,
                update,
                &mut fail,
            );
        }

        logger::start_capture();
        let stmts = parse(tokens, &filepath);
        let parser_logs = logger::take_captured();
        if stage == "parser" || stage == "all" {
            for stmt in &stmts {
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

            check_snapshot(
                "parser",
                filepath.as_path(),
                &mut result,
                &parser_logs,
                &mut failed_tests,
                update,
                &mut fail,
            );
        }

        logger::start_capture();
        let code = codegen(stmts).unwrap_or_else(|| "Error".to_owned());
        let codegen_logs = logger::take_captured();

        if stage == "codegen" || stage == "all" {
            let _ = writeln!(result, "{}", code);
            check_snapshot(
                "codegen",
                filepath.as_path(),
                &mut result,
                &codegen_logs,
                &mut failed_tests,
                update,
                &mut fail,
            );
        }

        if !filter.is_empty() {
            break;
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
