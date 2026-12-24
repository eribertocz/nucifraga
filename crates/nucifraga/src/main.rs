//! The program `nucifraga`.

use std::ffi::OsString;
use std::io::Write;
use std::process::ExitCode;

use nucifraga::texts::Language;

/// The only place that reads the arguments and the environment.
fn main() -> ExitCode {
    let arguments: Vec<OsString> = std::env::args_os().skip(1).collect();
    let system = Language::of_system(|name| std::env::var(name).ok());
    match answer(&arguments, system) {
        Ok(exit) => exit.into(),
        Err(reason) => {
            let said = nucifraga::failed(system);
            eprintln!("{}{reason}", said.unwrap_or_default());
            ExitCode::FAILURE
        }
    }
}

/// The code of exit, or why it could not answer.
fn answer(arguments: &[OsString], system: Language) -> Result<u8, String> {
    let ended = nucifraga::run(arguments, system).map_err(|broken| format!("{broken:?}"))?;
    let mut screen = std::io::stdout();
    let written = screen.write_all(ended.said.as_bytes());
    let written = written.and_then(|()| screen.flush());
    written.map_err(|error| error.to_string())?;
    Ok(ended.exit)
}
