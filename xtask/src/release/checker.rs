//! What `ornis-delivery` says of the files of the version, before anything is published (DEL-1.1).

use std::io::Write;
use std::path::Path;
use std::process::Command;

use serde::Deserialize;

use super::arrived::{self, SIGNATURE};
use super::files::{empty, read, write};
use crate::finding::Finding;
use crate::problem::Problem;
use crate::process::{self, Ended};

/// The only finding that a rehearsal admits: it signs nothing, because a signature is published in a register for ever.
const WITHOUT_SIGNATURE: &str = "ORN_DLV_SIGNATURE_MISSING";

/// It does not have the workflow of this repository among those that sign.
const UNKNOWN_SIGNER: &str = "ORN_DLV_SIGNER_UNEXPECTED";
const WORKFLOW: &str = "`.github/workflows/release.yml`";

/// Whether the files are signed already.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Signed {
    Yes,
    /// It is a rehearsal.
    NotYet,
}

/// For what the version is prepared.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Turn {
    /// To publish it.
    Tag,
    Rehearsal,
}

#[derive(Deserialize)]
struct Report {
    findings: Vec<Found>,
}

#[derive(Deserialize)]
struct Found {
    code: String,
    rule: String,
    file: String,
    location: Option<String>,
}

/// Runs the checker over a folder. Its report is written in `report`.
pub(super) fn check(
    checker: &Path,
    folder: &Path,
    report: &Path,
    signed: Signed,
) -> Result<Vec<Finding>, Problem> {
    let (text, ended) = ask(checker, folder, report)?;
    let findings = findings(&text, signed)?;
    // Its answer and its report say the same, or neither is believed.
    let has_to_pass = signed == Signed::Yes;
    if findings.is_empty() && ended.success != has_to_pass {
        return Err(Problem::new(
            checker.display().to_string(),
            format!(
                "its answer is not that of its report\n{}",
                ended.everything()
            ),
        ));
    }
    Ok(findings)
}

/// Its report, and how it ended.
fn ask(checker: &Path, folder: &Path, report: &Path) -> Result<(Vec<u8>, Ended), Problem> {
    let mut command = Command::new(checker);
    command.arg("check").arg(folder).arg("--report").arg(report);
    let ended = process::run(&mut command)?;
    let text = read(report)
        .map_err(|problem| Problem::new(problem.to_string(), ended.everything().trim()))?;
    Ok((text, ended))
}

/// Whether the checker accepts this repository as one that signs, before signing: it is asked with invented signatures in a
/// copy of the files, in the folder `work`. It refuses them all, and what counts is why.
pub(super) fn signer(
    checker: &Path,
    folder: &Path,
    work: &Path,
    turn: Turn,
    screen: &mut impl Write,
) -> Result<Vec<Finding>, Problem> {
    let copy = empty(&empty(work)?.join("files"))?;
    let files = arrived::signed(folder)?;
    for name in &files {
        write(&copy.join(name), read(&folder.join(name))?)?;
        write(&copy.join(format!("{name}{SIGNATURE}")), "{}")?;
    }
    let (text, _) = ask(checker, &copy, &work.join("report.json"))?;
    let mut found = parse(&text)?.findings;
    found.retain(|one| one.file.ends_with(SIGNATURE));
    if found.len() < files.len() {
        let place = checker.display().to_string();
        return Err(Problem::new(place, "it did not look at every signature"));
    }
    if found.iter().all(|one| one.code != UNKNOWN_SIGNER) {
        return Ok(Vec::new());
    }
    let reason = format!(
        "it answers {UNKNOWN_SIGNER} to any signature of this repository: it needs a version of `ornis` whose table of who \
         signs (CMP-6) has its {WORKFLOW}; nothing was signed or sent"
    );
    match turn {
        Turn::Tag => Ok(vec![Finding::new("DEL-1.1", "the checker of C6", reason)]),
        Turn::Rehearsal => writeln!(screen, "::warning title=The next tag will stop::{reason}")
            .map(|()| Vec::new())
            .map_err(|error| Problem::new("the screen", error)),
    }
}

fn parse(report: &[u8]) -> Result<Report, Problem> {
    serde_json::from_slice(report).map_err(|error| Problem::new("the report", error))
}

/// What has to be corrected of what a report says.
fn findings(report: &[u8], signed: Signed) -> Result<Vec<Finding>, Problem> {
    let report = parse(report)?;
    let admitted = |found: &&Found| signed == Signed::NotYet && found.code == WITHOUT_SIGNATURE;
    let left = report.findings.iter().filter(|found| !admitted(found));
    Ok(left
        .map(|found| {
            let location = found.location.as_deref().unwrap_or_default();
            let place = format!("{}{location}", found.file);
            let reason = format!("{} ({} of C6)", found.code, found.rule);
            Finding::new("DEL-1.1", place, reason)
        })
        .collect())
}

#[cfg(test)]
mod tests;
