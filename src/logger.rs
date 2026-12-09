pub enum LogLevel {
    Info,
    Warn,
    Error,
}

pub fn log(stage: impl std::fmt::Display, level: LogLevel, msg: impl std::fmt::Display) {
    match level {
        LogLevel::Info => {
            println!(
                "\x1b[37m[{}] INFO:\x1b[0m {}",
                stage.to_string().to_ascii_uppercase(),
                msg
            )
        }
        LogLevel::Warn => {
            println!(
                "\x1b[33m[{}] WARN:\x1b[0m {}",
                stage.to_string().to_ascii_uppercase(),
                msg
            )
        }
        LogLevel::Error => eprintln!(
            "\x1b[31m[{}] ERROR:\x1b[0m {}",
            stage.to_string().to_ascii_uppercase(),
            msg
        ),
    }
}
