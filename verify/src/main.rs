//! `nucifraga-verify`: verifies the record of Nucifraga without it (THR-7.6, AUD-2.5). It is written from the rules of
//! the specification and shares no code with the service, so that a mistake of one is seen by the other. It reads no
//! configuration, needs no secret, opens no connection and writes nothing but its answer.

mod arguments;
mod base64url;
mod canonical;
mod disk;
mod fault;
mod hash;
mod installation;
mod outside;
mod program;
mod record;
mod schema;
mod seals;
mod storage;
mod stream;
mod verification;
mod words;

#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::io::Write;
use std::process::ExitCode;

/// Where a system says its language, the first one with a value (DEL-2.3).
const LANGUAGE: [&str; 3] = ["LC_ALL", "LC_MESSAGES", "LANG"];

fn main() -> ExitCode {
    let arguments: Vec<OsString> = std::env::args_os().skip(1).collect();
    let mut languages = LANGUAGE.iter().filter_map(std::env::var_os);
    let language = languages.find(|one| !one.is_empty());
    let language = language.as_ref().and_then(|one| one.to_str());
    match program::answer(&arguments, language) {
        Ok(answer) => match writeln!(std::io::stdout(), "{}", answer.text) {
            Ok(()) => ExitCode::from(answer.exit),
            // Nobody reads the answer, so nobody may take it for a good one.
            Err(_) => ExitCode::FAILURE,
        },
        Err(_) => ExitCode::FAILURE,
    }
}
