//! The programs that the checks call: Cargo, git, the client of the host and Python.

use std::ffi::OsStr;
use std::path::Path;
use std::process::{Command, Output};

use crate::problem::Problem;

/// What a program left when it ended.
pub(crate) struct Ended {
    pub(crate) success: bool,
    pub(crate) output: String,
    pub(crate) errors: String,
}

impl Ended {
    /// The two outputs, one after the other, for whoever has to correct what failed.
    pub(crate) fn everything(&self) -> String {
        format!("{}{}", self.output, self.errors)
    }
}

/// A call to Cargo in a folder. What an outer measure of coverage left in the environment does not reach it.
pub(crate) fn cargo(folder: &Path) -> Command {
    let mut command = Command::new("cargo");
    command
        .current_dir(folder)
        .env_remove("RUSTFLAGS")
        .env_remove("LLVM_PROFILE_FILE")
        .env_remove("CARGO_TARGET_DIR")
        .env("CARGO_TERM_COLOR", "never");
    command
}

/// Runs a program to its end. It fails only if the program cannot be started.
pub(crate) fn run(command: &mut Command) -> Result<Ended, Problem> {
    let Output {
        status,
        stdout,
        stderr,
    } = command
        .output()
        .map_err(|error| Problem::new(name(command), error))?;
    Ok(Ended {
        success: status.success(),
        output: String::from_utf8_lossy(&stdout).into_owned(),
        errors: String::from_utf8_lossy(&stderr).into_owned(),
    })
}

/// Runs a program that has to end well, and gives what it wrote.
pub(crate) fn read(command: &mut Command) -> Result<String, Problem> {
    let ended = run(command)?;
    if ended.success {
        Ok(ended.output)
    } else {
        Err(Problem::new(name(command), ended.errors.trim()))
    }
}

fn name(command: &Command) -> String {
    std::iter::once(command.get_program())
        .chain(command.get_args())
        .map(OsStr::to_string_lossy)
        .collect::<Vec<_>>()
        .join(" ")
}
