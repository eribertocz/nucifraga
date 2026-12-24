//! Licenses, notices of security and notices of abandonment (TEC-4.3, TEC-4.5), with `cargo deny` and its `deny.toml`.

use std::process::Command;

use serde::Deserialize;

use crate::finding::Finding;
use crate::problem::Problem;
use crate::process;
use crate::repository::Repository;

/// The version that the CI installs, with the command that `Problem` tells.
pub(crate) const VERSION: &str = "0.22.3";

/// A line of what `cargo deny` writes.
#[derive(Deserialize)]
struct Line {
    #[serde(rename = "type")]
    kind: String,
    fields: Fields,
}

#[derive(Deserialize)]
struct Fields {
    #[serde(default)]
    severity: String,
    #[serde(default)]
    code: Option<String>,
    #[serde(default)]
    message: String,
    #[serde(default)]
    graphs: Vec<Graph>,
}

/// The library of which a line speaks. Who brings it is not read.
#[derive(Deserialize)]
struct Graph {
    #[serde(rename = "Krate")]
    library: Named,
}

#[derive(Deserialize)]
struct Named {
    name: String,
    version: String,
}

/// It fails if `cargo deny` is not installed, has another version or cannot do its work.
pub(crate) fn check_advisories(repository: &Repository) -> Result<Vec<Finding>, Problem> {
    let version = process::run(process::cargo(repository.root()).args(["deny", "--version"]))?;
    if version.output.trim() != format!("cargo-deny {VERSION}") {
        let install = format!("cargo install --locked cargo-deny@{VERSION}");
        let reason = format!("version {VERSION} is needed: {install}");
        return Err(Problem::new("cargo deny", reason));
    }
    judge(&mut command(repository))
}

pub(super) fn command(repository: &Repository) -> Command {
    let mut command = process::cargo(repository.root());
    command.args(["deny", "--locked", "--format", "json", "check"]);
    command
}

pub(super) fn judge(deny: &mut Command) -> Result<Vec<Finding>, Problem> {
    let ended = process::run(deny)?;
    let findings = read(&ended.errors);
    if findings.is_empty() && !ended.success {
        return Err(Problem::new("cargo deny", ended.everything()));
    }
    Ok(findings)
}

fn read(lines: &str) -> Vec<Finding> {
    let lines = lines
        .lines()
        .filter_map(|line| serde_json::from_str::<Line>(line).ok());
    let errors = lines.filter(|line| line.kind == "diagnostic" && line.fields.severity == "error");
    let mut findings: Vec<Finding> = errors
        .map(|Line { fields, .. }| {
            let code = fields.code.unwrap_or_default();
            let names: Vec<String> = fields.graphs.iter().map(Graph::told).collect();
            let place = if names.is_empty() {
                "deny.toml".to_owned()
            } else {
                names.join(", ")
            };
            Finding::new(rule(&code), place, format!("{code}: {}", fields.message))
        })
        .collect();
    findings.sort();
    findings.dedup();
    findings
}

impl Graph {
    fn told(&self) -> String {
        format!("{} {}", self.library.name, self.library.version)
    }
}

fn rule(code: &str) -> &'static str {
    match code {
        "rejected" | "unlicensed" | "no-license-field" => "TEC-4.3",
        "source-not-allowed" | "git-source-underspecified" | "wildcard" => "TEC-4.2",
        _ => "TEC-4.5",
    }
}
