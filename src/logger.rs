use std::cell::RefCell;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LogLevel {
    Info,
    Warn,
    Error,
    Success,
}

thread_local! { static CAPTURE: RefCell<Option<String>> = const {
    RefCell::new(None)
};}

pub fn take_captured() -> String {
    CAPTURE.with_borrow_mut(|buf| buf.take().unwrap_or_default())
}

pub fn start_capture() {
    CAPTURE.with_borrow_mut(|buf| *buf = Some(String::new()));
}

pub fn format_msg(
    stage: impl std::fmt::Display,
    level: &LogLevel,
    msg: impl std::fmt::Display,
) -> String {
    match level {
        LogLevel::Info => {
            format!(
                "\x1b[37m[{}] INFO:\x1b[0m {}",
                stage.to_string().to_ascii_uppercase(),
                msg,
            )
        }
        LogLevel::Warn => {
            format!(
                "\x1b[33m[{}] WARN:\x1b[0m {}",
                stage.to_string().to_ascii_uppercase(),
                msg
            )
        }

        LogLevel::Success => {
            format!(
                "\x1b[32m[{}] SUCCESS:\x1b[0m {}",
                stage.to_string().to_ascii_uppercase(),
                msg,
            )
        }
        LogLevel::Error => {
            format!(
                "\x1b[31m[{}] ERROR:\x1b[0m {}",
                stage.to_string().to_ascii_uppercase(),
                msg,
            )
        }
    }
}

pub fn log(stage: impl std::fmt::Display, level: LogLevel, msg: impl std::fmt::Display) {
    let captured = CAPTURE.with_borrow_mut(|buf| {
        if let Some(s) = buf {
            use std::fmt::Write;
            let _ = writeln!(s, "{}", format_msg(&stage, &level, &msg));
            true
        } else {
            false
        }
    });

    if !captured {
        match level {
            LogLevel::Info | LogLevel::Warn | LogLevel::Success => {
                println!("{}", format_msg(stage, &level, msg));
            }
            LogLevel::Error => eprintln!("{}", format_msg(stage, &level, msg)),
        }
    }
}
