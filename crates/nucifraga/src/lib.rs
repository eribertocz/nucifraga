//! The program of Nucifraga: its commands, the texts that a person reads and the file of configuration.

pub mod answer;
pub mod backup;
pub mod broken;
pub mod check;
mod clock;
pub mod commands;
pub mod configuration;
mod inside;
pub mod keys;
mod named;
pub mod nearest;
pub mod probe;
pub mod restore;
pub mod serve;
mod storage;
pub mod texts;
pub mod verify;
pub mod version;

use std::ffi::OsString;

use answer::{Answer, Fault, Faults};
use broken::Broken;
use commands::Command;
use texts::{Catalog, Language};

/// How a command ended.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Ended {
    /// What it says in the standard output. Of `serve`, which has already said it in the log, nothing.
    pub said: String,
    /// Its code of exit (OPS-1.1).
    pub exit: u8,
}

/// Does what the arguments ask, without the name of the program, and says it in the language of the configuration or,
/// if it does not say one, in that of the operating system (DEL-2.3).
///
/// # Errors
///
/// The program has a mistake, and there is no answer.
pub fn run(arguments: &[OsString], system: Language) -> Result<Ended, Broken> {
    let log = |exit| Ended {
        said: String::new(),
        exit,
    };
    let (answer, language) = match commands::read(arguments) {
        Ok(Command::Serve { configuration }) => {
            return serve::serve(&configuration, system).map(log);
        }
        Err(answer) if answer.command() == commands::SERVE => {
            return serve::refuse(&answer, system).map(log);
        }
        Ok(Command::Probe { configuration }) => probe::probe(&configuration),
        Ok(Command::Version) => (
            Answer::new(commands::VERSION, Faults::default(), Vec::new()),
            None,
        ),
        Ok(Command::Check { configuration }) => check::check(&configuration),
        Ok(Command::KeysNew { folder }) => (keys::new(&folder), None),
        Ok(Command::KeysChange {
            configuration,
            file,
            damage,
        }) => keys::change(&configuration, &file, damage),
        Ok(Command::Backup {
            configuration,
            destination,
            damage,
        }) => backup::backup(&configuration, &destination, damage),
        Ok(Command::VerifyBackup { source }) => (verify::verify_backup(&source), None),
        Ok(Command::Restore {
            configuration,
            order,
        }) => restore::restored(&configuration, &order),
        Err(answer) => (answer, None),
    };
    let catalog = Catalog::of(language.unwrap_or(system))?;
    let said = if commands::asks_for_a_report(arguments) {
        answer.json(&catalog)?
    } else if answer.command() == commands::VERSION && answer.exit() == 0 {
        // The same in both languages, so it is no text of a catalog.
        format!("nucifraga {}\n", env!("CARGO_PKG_VERSION"))
    } else {
        answer.sentences(&catalog)?
    };
    let exit = answer.exit();
    Ok(Ended { said, exit })
}

/// What a command says when something failed inside.
///
/// # Errors
///
/// Not even that can be said.
pub fn failed(system: Language) -> Result<String, Broken> {
    Answer::new(commands::UNKNOWN, Fault::inside().into(), Vec::new())
        .sentences(&Catalog::of(system)?)
}

#[cfg(test)]
mod tests;
