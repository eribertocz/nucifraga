//! What `ornis-delivery` says of the files of the version, before anything is published (DEL-1.1).

use std::path::Path;
use std::process::Command;

use serde::Deserialize;

use super::files::read;
use crate::finding::Finding;
use crate::problem::Problem;
use crate::process;

/// The only finding that a rehearsal admits: it signs nothing, because a signature is published in a register for ever.
const WITHOUT_SIGNATURE: &str = "ORN_DLV_SIGNATURE_MISSING";

/// Whether the files are signed already.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Signed {
    Yes,
    /// It is a rehearsal.
    NotYet,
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
    let mut command = Command::new(checker);
    command.arg("check").arg(folder).arg("--report").arg(report);
    let ended = process::run(&mut command)?;
    let text = read(report)
        .map_err(|problem| Problem::new(problem.to_string(), ended.everything().trim()))?;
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

/// What has to be corrected of what a report says.
fn findings(report: &[u8], signed: Signed) -> Result<Vec<Finding>, Problem> {
    let report: Report =
        serde_json::from_slice(report).map_err(|error| Problem::new("the report", error))?;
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
