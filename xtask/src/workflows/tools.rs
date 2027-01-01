//! With what a version is made: only the tools that the specification names, each one fixed (TEC-3.6).

use super::yaml::Node;
use super::{Workflow, steps};
use crate::finding::Finding;

const RULE: &str = "TEC-3.6";

/// The workflows that make the program that is delivered, or try it.
const OF_THE_RELEASE: [&str; 2] = [
    ".github/workflows/night.yml",
    ".github/workflows/release.yml",
];

/// That they are fixed by their commit is looked at with those of every workflow.
const ACTIONS: [&str; 4] = [
    "actions/attest-build-provenance",
    "actions/checkout",
    "actions/download-artifact",
    "actions/upload-artifact",
];

/// What begins a line. The machines of the CI have them, except what is in [`PACKAGES`]. What is downloaded comes only by its
/// program, which compares it (TEC-3.7).
const COMMANDS: [&str; 8] = [
    "cargo xtask release",
    "cp ",
    "git config ",
    "mkdir ",
    "plutil ",
    "python3 xtask/downloads.py ",
    "skopeo ",
    "sudo apt-get ",
];

const PACKAGES: [&str; 2] = ["musl-tools", "skopeo"];

pub(super) fn check(workflow: &Workflow<'_>) -> Vec<Finding> {
    let mut findings = Vec::new();
    if !OF_THE_RELEASE.contains(&workflow.path) {
        return findings;
    }
    for (name, job) in workflow.jobs() {
        let mut found = Vec::new();
        for step in steps(job) {
            let text = |key: &str| step.get(key).and_then(Node::text).unwrap_or_default();
            let action = text("uses").split('@').next().unwrap_or_default();
            if !action.is_empty() && !ACTIONS.contains(&action) {
                found.push(format!("the action `{action}` is not one of the release"));
            }
            for line in text("run").lines() {
                found.extend(command(line.trim()));
            }
        }
        let found = found.into_iter();
        findings.extend(found.map(|reason| workflow.finding(RULE, name, reason)));
    }
    findings
}

fn command(line: &str) -> Vec<String> {
    let known = COMMANDS.iter().any(|begins| line.starts_with(begins));
    if !known && !line.is_empty() {
        return vec![format!("the tool of `{line}` is not one of the release")];
    }
    let Some((_, asked)) = line.split_once("apt-get install ") else {
        return Vec::new();
    };
    let packages = asked
        .split_whitespace()
        .filter(|word| !word.starts_with('-'));
    let others = packages.filter(|package| !PACKAGES.contains(package));
    others
        .map(|package| format!("the package `{package}` is not one of the release"))
        .collect()
}
