//! The tools of the repository: `cargo xtask check` and the others that `cargo xtask` lists.

mod architecture;
mod change;
mod checks;
mod code;
mod command;
mod contracts;
mod dependencies;
mod finding;
mod host;
mod measures;
mod pages;
mod problem;
mod process;
mod release;
mod repository;
mod source;
mod suite;
#[cfg(test)]
mod tests;
mod version;
mod workflows;

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::SystemTime;

use checks::{Context, Place};
use dependencies::Day;
use repository::Repository;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match command::run(&arguments, &context(), &mut std::io::stdout()) {
        Ok(command::Ended::Well) => ExitCode::SUCCESS,
        Ok(command::Ended::Badly) => ExitCode::FAILURE,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}

/// The only place that reads the environment and the clock.
fn context() -> Context {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    let written = |name: &str| std::env::var(name).ok().filter(|value| !value.is_empty());
    let home = std::env::home_dir().unwrap_or_default().join(".cargo");
    Context {
        repository: Repository::new(folder.parent().unwrap_or(folder)),
        place: written("GITHUB_ACTIONS").map_or(Place::Here, |_| Place::Ci),
        today: Day::of(SystemTime::now()),
        cargo_home: written("CARGO_HOME").map_or(home, PathBuf::from),
        branch: written("GITHUB_HEAD_REF"),
        number: written("CHANGE_NUMBER").and_then(|number| number.parse().ok()),
        ask: |address| process::read(Command::new("gh").args(["api", address])),
    }
}
