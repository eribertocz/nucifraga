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
            eprintln!("{}{reason}", nucifraga::failed(system).unwrap_or_default());
            ExitCode::FAILURE
        }
    }
}

/// The code of exit, or why it could not answer. What the system says goes after its label (ERR-1.4).
fn answer(arguments: &[OsString], system: Language) -> Result<u8, String> {
    let ended = nucifraga::run(arguments, system).map_err(|broken| broken.to_string())?;
    if ended.said.is_empty() {
        // What was said in a log may still be waiting for its reader, and nobody else can write there.
        return Ok(ended.exit);
    }
    let mut screen = std::io::stdout();
    let written = screen.write_all(ended.said.as_bytes());
    let written = written.and_then(|()| screen.flush());
    written.map_err(|error| format!("system: {error}"))?;
    Ok(ended.exit)
}
