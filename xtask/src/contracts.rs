//! What is already published is only added to (ENG-3.1).

use std::collections::BTreeSet;

use serde_json::Value;

use crate::finding::Finding;
use crate::problem::Problem;
use crate::process;
use crate::repository::Repository;
use crate::version::Version;

const FOLDER: &str = "contracts/schemas/";
/// The keys of a schema whose names are seen from outside.
const WITH_NAMES: [&str; 2] = ["properties", "$defs"];

/// Compares the contracts with those of the last release. Before the first one there is nothing to compare.
pub(crate) fn check_contracts(repository: &Repository) -> Result<Vec<Finding>, Problem> {
    let Some(release) = last_release(repository)? else {
        return Ok(Vec::new());
    };
    let mut findings = Vec::new();
    let list =
        process::read(&mut repository.git(["ls-tree", "-r", "--name-only", &release, FOLDER]))?;
    for path in list.lines() {
        let before = process::read(&mut repository.git(["show", &format!("{release}:{path}")]))?;
        if !repository.exists(path) {
            findings.push(Finding::new(
                "ENG-3.1",
                path,
                format!("{release} has it, and this change removes it"),
            ));
            continue;
        }
        let missing = lost(
            &parse(path, &before)?,
            &parse(path, &repository.read(path)?)?,
        );
        findings.extend(missing.into_iter().map(|name| {
            Finding::new(
                "ENG-3.1",
                path,
                format!("{release} has `{name}`, and this change removes it"),
            )
        }));
    }
    Ok(findings)
}

fn last_release(repository: &Repository) -> Result<Option<String>, Problem> {
    let tags = process::read(&mut repository.git([
        "for-each-ref",
        "--merged=HEAD",
        "--format=%(refname:short)",
        "refs/tags",
    ]))?;
    let versions = tags
        .lines()
        .filter_map(|tag| Some((Version::of_tag(tag)?, tag)));
    Ok(versions.max().map(|(_, tag)| tag.to_owned()))
}

fn parse(path: &str, content: &str) -> Result<Value, Problem> {
    serde_json::from_str(content).map_err(|error| Problem::new(path, error))
}

/// The names and the values of a schema that the new one no longer has, with their path.
fn lost(before: &Value, after: &Value) -> BTreeSet<String> {
    let after = names(after, "");
    names(before, "")
        .into_iter()
        .filter(|name| !after.contains(name))
        .collect()
}

fn names(schema: &Value, path: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    match schema {
        Value::Object(entries) => {
            for (key, value) in entries {
                let place = format!("{path}/{key}");
                if let (true, Value::Object(inner)) = (WITH_NAMES.contains(&key.as_str()), value) {
                    found.extend(inner.keys().map(|name| format!("{place}/{name}")));
                }
                if let ("enum", Value::Array(values)) = (key.as_str(), value) {
                    found.extend(values.iter().map(|value| format!("{place}/{value}")));
                }
                found.extend(names(value, &place));
            }
        }
        Value::Array(items) => {
            for (at, item) in items.iter().enumerate() {
                found.extend(names(item, &format!("{path}/{at}")));
            }
        }
        _ => {}
    }
    found
}

#[cfg(test)]
mod tests;
