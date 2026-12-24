//! The whole suite: every test passes (TST-1.1), two runs say the same (ENG-1.5, ENG-1.11) and enough code is run (TST-2.1).

mod coverage;
mod output;

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use serde::Deserialize;

use crate::architecture::Order;
use crate::finding::Finding;
use crate::problem::Problem;
use crate::process;
use crate::repository::Repository;
use crate::source::Source;

/// Each process has another seed for its maps without order, so two runs are enough to see one that comes out.
/// The second run is also the one that counts what is run, so that nothing is built a third time.
pub(crate) fn check_suite(
    repository: &Repository,
    order: &Order,
    sources: &[Source],
) -> Result<Vec<Finding>, Problem> {
    let first = process::run(suite(&mut process::cargo(repository.root())))?;
    if !first.success {
        return Ok(vec![failed(&first)]);
    }
    let folder = Folder::new(repository)?;
    let second = process::run(suite(&mut folder.cargo(repository)))?;
    if !second.success {
        return Ok(vec![failed(&second)]);
    }
    let mut findings = output::compare(&first.output, &second.output);
    let export = folder.export(repository)?;
    findings.extend(coverage::check(&export, repository.root(), order, sources)?);
    Ok(findings)
}

fn suite(cargo: &mut Command) -> &mut Command {
    cargo.args([
        "test",
        "--workspace",
        "--all-features",
        "--locked",
        "--no-fail-fast",
        "--",
        "--show-output",
    ])
}

fn failed(ended: &process::Ended) -> Finding {
    Finding::new(
        "TST-1.1",
        "cargo test",
        format!("a test fails, or does not compile\n{}", ended.everything()),
    )
}

/// Where the counted run is built and where it writes its counts.
struct Folder {
    target: PathBuf,
    counts: PathBuf,
}

/// A program of tests, in a line of what Cargo writes.
#[derive(Deserialize)]
struct Built {
    executable: Option<String>,
}

impl Folder {
    /// Without the counts of an earlier run.
    fn new(repository: &Repository) -> Result<Self, Problem> {
        let target = repository.root().join("target").join("coverage");
        let counts = target.join("counts");
        if counts.exists() {
            fs::remove_dir_all(&counts)
                .map_err(|error| Problem::new("target/coverage/counts", error))?;
        }
        Ok(Self { target, counts })
    }

    fn cargo(&self, repository: &Repository) -> Command {
        let mut cargo = process::cargo(repository.root());
        cargo
            .env("CARGO_TARGET_DIR", &self.target)
            .env("RUSTFLAGS", "-Cinstrument-coverage")
            .env("LLVM_PROFILE_FILE", self.counts.join("%p-%m.profraw"));
        cargo
    }

    /// What the tools of LLVM, which come with the compiler, say of each region of the code.
    fn export(&self, repository: &Repository) -> Result<String, Problem> {
        let tools = tools(repository)?;
        let entries = fs::read_dir(&self.counts)
            .map_err(|error| Problem::new("target/coverage/counts", error))?;
        let raw = entries.filter_map(Result::ok).map(|entry| entry.path());
        let merged = self.target.join("all.profdata");
        let mut merge = Command::new(tools.join("llvm-profdata"));
        process::read(
            merge
                .args(["merge", "-sparse", "-o"])
                .arg(&merged)
                .args(raw),
        )?;

        let mut list = self.cargo(repository);
        let built = process::read(list.args([
            "test",
            "--workspace",
            "--all-features",
            "--locked",
            "--no-run",
            "--message-format=json",
        ]))?;
        let lines = built
            .lines()
            .filter_map(|line| serde_json::from_str::<Built>(line).ok());
        let programs = lines.filter_map(|line| line.executable);
        let mut export = Command::new(tools.join("llvm-cov"));
        export
            .args([
                "export",
                "--format=text",
                "--skip-expansions",
                "--instr-profile",
            ])
            .arg(&merged);
        for program in programs {
            export.args(["--object", &program]);
        }
        process::read(&mut export)
    }
}

/// The folder of `llvm-cov`, beside the libraries of the compiler for this system.
fn tools(repository: &Repository) -> Result<PathBuf, Problem> {
    let mut rustc = Command::new("rustc");
    let printed = process::read(
        rustc
            .current_dir(repository.root())
            .args(["--print", "target-libdir"]),
    )?;
    let libraries = PathBuf::from(printed.trim());
    let folder = libraries.parent().map(|parent| parent.join("bin"));
    folder.ok_or_else(|| Problem::new("rustc", "it does not say where its libraries are"))
}

#[cfg(test)]
mod tests;
