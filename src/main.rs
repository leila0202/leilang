use leilang::codegen::codegen;
use leilang::logger::LogLevel;
use leilang::logger::log;
use leilang::parser::*;
use leilang::tokenizer::*;
use std::env;
use std::fs;
use std::fs::read_to_string;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::process::ExitCode;

fn usage(programname: &str) {
    println!("      Usage:");
    println!("      {} <input.lei> [-o output]", programname);
}

fn main() -> ExitCode {
    let mut args = env::args();
    let programname = args
        .next()
        .expect("Argument 0 programname should always exist");
    if args.len() < 1 {
        log("cli", LogLevel::Error, "No input file was provided.");
        usage(&programname);
        return ExitCode::FAILURE;
    }

    let mut filepath: Option<PathBuf> = None;

    let thirdparty_path = "./thirdparty-bins/";

    let mut output_path = PathBuf::new();
    while let Some(arg) = args.next() {
        if !arg.starts_with("-") && filepath.is_none() {
            filepath = Some(PathBuf::from(arg));
            continue;
        }
        match arg.as_str() {
            "-o" => {
                output_path = match args.next() {
                    None => {
                        log("cli", LogLevel::Error, "No output file was provided.");
                        usage(&programname);
                        return ExitCode::FAILURE;
                    }

                    Some(s) => {
                        if s.starts_with("-") {
                            log(
                                "cli",
                                LogLevel::Error,
                                format!(
                                    "Invalid output name \"{}\" was provided. Consider removing \"-\"",
                                    s
                                ),
                            );
                            usage(&programname);
                            return ExitCode::FAILURE;
                        }
                        PathBuf::from(s)
                    }
                }
            }
            other => {
                log("cli", LogLevel::Error, format!("Unknown flag {}", other));
                usage(&programname);
                return ExitCode::FAILURE;
            }
        }
    }

    let content = read_to_string(Path::new(filepath.as_ref().unwrap()));

    let content = match content {
        Ok(s) => s,
        Err(e) => {
            log(
                "lexer",
                LogLevel::Error,
                format!(
                    "Could not read File \"{}\" because: {}",
                    filepath.unwrap().display(),
                    e
                ),
            );

            return ExitCode::FAILURE;
        }
    };

    let content = content.trim();
    let lexer = Lexer {
        iter: content.chars().peekable(),
        col: 1,
        row: 1,
    };

    let tokens = tokenize(lexer, filepath.as_ref().unwrap());

    let stmts = parse(tokens, filepath.as_ref().unwrap());
    let Some(asm) = codegen(stmts) else {
        return ExitCode::FAILURE;
    };
    if output_path.is_empty() {
        output_path = filepath.unwrap().file_stem().unwrap().into();
    }

    let stem = PathBuf::from(&output_path);

    let mut safe_stem = String::new();
    for c in stem.to_string_lossy().chars() {
        match c {
            'ä' => safe_stem.push_str("ae"),
            'ö' => safe_stem.push_str("oe"),
            'ü' => safe_stem.push_str("ue"),
            'Ä' => safe_stem.push_str("Ae"),
            'Ö' => safe_stem.push_str("Oe"),
            'Ü' => safe_stem.push_str("Ue"),
            'ß' => safe_stem.push_str("ss"),
            c if c.is_ascii_alphanumeric() || c == '_' || c == '-' => safe_stem.push(c),
            _ => safe_stem.push('_'),
        }
    }

    if safe_stem != stem.to_string_lossy() {
        log(
            "compiler",
            LogLevel::Warn,
            format!(
                "Outputfile \"{}\" contained non-ASCII characters. Renamed to \"{}\"",
                stem.display(),
                safe_stem
            ),
        );
    }

    let build_path = &PathBuf::from("./build");
    let asm_path = &build_path
        .join(&safe_stem)
        .with_added_extension("asm")
        .to_string_lossy()
        .replace("\\", "/");

    let obj_path = &build_path
        .join(&safe_stem)
        .with_added_extension("obj")
        .to_string_lossy()
        .replace("\\", "/");

    let exe_path = &build_path
        .join(&safe_stem)
        .with_added_extension("exe")
        .to_string_lossy()
        .replace("\\", "/");

    if let Err(err) = fs::create_dir_all(build_path) {
        log(
            "compiler",
            LogLevel::Error,
            format!(
                "Could not create Folder \"{}\" because: {}",
                build_path.display(),
                err
            ),
        );
        return ExitCode::FAILURE;
    }

    if let Err(err) = fs::write(asm_path, asm) {
        log(
            "compiler",
            LogLevel::Error,
            format!("Could not write File \"{}\" because: {}", asm_path, err),
        );
        return ExitCode::FAILURE;
    }

    log(
        "compiler",
        LogLevel::Info,
        format!("Generated {}", asm_path),
    );

    let mut cmd = Command::new(thirdparty_path.to_owned() + "nasm");

    let cmd = cmd
        .args(["-f", "win64", "-w+all", "-w-reloc-rel-dword"])
        .arg(asm_path)
        .arg("-o")
        .arg(obj_path);

    let args = cmd
        .get_args()
        .map(|a| a.to_string_lossy())
        .collect::<Vec<_>>()
        .join(" ");
    let output = cmd.output().expect("should run");

    let mut prog_name = Path::new(cmd.get_program())
        .file_name()
        .unwrap_or_default()
        .to_string_lossy();

    let mut log_level = LogLevel::Info;

    if output.status.success() {
        log(
            "compiler",
            LogLevel::Info,
            format!("{} {}", prog_name, args),
        );
        for line in String::from_utf8_lossy(&output.stderr).lines() {
            if line.contains("warn") {
                log_level = LogLevel::Warn;
            } else if line.contains("error") {
                log_level = LogLevel::Error;
            }
            log(&prog_name, log_level, line);
        }

        log(
            "compiler",
            LogLevel::Info,
            format!("Generated {}", obj_path),
        );
    } else {
        for line in String::from_utf8_lossy(&output.stderr).lines() {
            if line.contains("error") {
                log(&prog_name, LogLevel::Error, line);
            }
        }

        return ExitCode::FAILURE;
    }

    let mut cmd = Command::new("ld");
    let cmd =
        cmd.arg(obj_path)
            .arg("-o")
            .arg(exe_path)
            .args(["-lkernel32", "-e", "mainCRTStartup"]);

    let args = cmd
        .get_args()
        .map(|a| a.to_string_lossy())
        .collect::<Vec<_>>()
        .join(" ");
    let output = cmd.output().expect("should run");

    prog_name = Path::new(cmd.get_program())
        .file_name()
        .unwrap_or_default()
        .to_string_lossy();
    if output.status.success() {
        log(
            "compiler",
            LogLevel::Info,
            format!("{} {}", prog_name, args),
        );
        for line in String::from_utf8_lossy(&output.stderr).lines() {
            if line.contains("warn") {
                log(&prog_name, LogLevel::Warn, line);
            }
        }

        fs::rename(
            exe_path,
            build_path.join(output_path.with_added_extension("exe")),
        )
        .ok();
        let exe_path = build_path
            .join(output_path.with_added_extension("exe"))
            .to_string_lossy()
            .replace("\\", "/");
        log(
            "compiler",
            LogLevel::Info,
            format!("Generated {}", exe_path),
        );
    } else {
        for line in String::from_utf8_lossy(&output.stderr).lines() {
            log(cmd.get_program().display(), LogLevel::Error, line);
        }

        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
