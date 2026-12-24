//! `NOTICES`: what is delivered from others, with its licence. It is written by `cargo xtask notices`, never by hand.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use serde::Deserialize;

use crate::finding::Finding;
use crate::problem::Problem;
use crate::process;
use crate::repository::Repository;

const PATH: &str = "NOTICES";
const BEGINNING: &str = "Nucifraga\nLicensed under the Apache License, Version 2.0. See LICENSE.\n\n\
    Written by `cargo xtask notices`. Not edited by hand.\n\n";

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
    resolve: Resolve,
}

#[derive(Deserialize)]
struct Package {
    id: String,
    name: String,
    version: String,
    license: Option<String>,
    source: Option<String>,
    manifest_path: String,
}

#[derive(Deserialize)]
struct Resolve {
    nodes: Vec<Node>,
}

#[derive(Deserialize)]
struct Node {
    id: String,
    deps: Vec<Edge>,
}

#[derive(Deserialize)]
struct Edge {
    pkg: String,
    dep_kinds: Vec<EdgeKind>,
}

#[derive(Deserialize)]
struct EdgeKind {
    kind: Option<String>,
}

pub(crate) fn check_notices(repository: &Repository) -> Result<Option<Finding>, Problem> {
    let same = repository.read(PATH)? == notices(repository)?;
    Ok((!same).then(|| {
        Finding::new(
            "ENG-2.2",
            PATH,
            "it is not up to date: run `cargo xtask notices`",
        )
    }))
}

pub(crate) fn write_notices(repository: &Repository) -> Result<(), Problem> {
    let text = notices(repository)?;
    fs::write(repository.root().join(PATH), text).map_err(|error| Problem::new(PATH, error))
}

fn notices(repository: &Repository) -> Result<String, Problem> {
    let text = process::read(process::cargo(repository.root()).args([
        "metadata",
        "--locked",
        "--format-version=1",
        "--all-features",
    ]))?;
    let metadata: Metadata =
        serde_json::from_str(&text).map_err(|error| Problem::new("cargo metadata", error))?;
    let delivered = delivered(&metadata);
    let mut lines: Vec<String> = metadata
        .packages
        .iter()
        .filter(|package| package.source.is_some() && delivered.contains(package.id.as_str()))
        .map(|package| {
            let license = package.license.as_deref().unwrap_or("see its files");
            format!("- {} {}: {license}\n", package.name, package.version)
        })
        .collect();
    lines.sort();
    let introduction = if lines.is_empty() {
        "Nothing of others is delivered yet.\n"
    } else {
        "It is delivered with these libraries, each one with its licence:\n\n"
    };
    Ok(format!("{BEGINNING}{introduction}{}", lines.concat()))
}

/// What the crates of the product bring, without what is only for tests or for building.
fn delivered(metadata: &Metadata) -> BTreeSet<&str> {
    let nodes: BTreeMap<&str, &Node> = metadata
        .resolve
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node))
        .collect();
    let mut waiting: Vec<&str> = metadata
        .packages
        .iter()
        .filter(|one| {
            one.source.is_none() && one.manifest_path.replace('\\', "/").contains("/crates/")
        })
        .map(|package| package.id.as_str())
        .collect();
    let mut seen = BTreeSet::new();
    while let Some(id) = waiting.pop() {
        if !seen.insert(id) {
            continue;
        }
        let edges = nodes
            .get(id)
            .map(|node| node.deps.as_slice())
            .unwrap_or_default();
        let used = edges
            .iter()
            .filter(|edge| edge.dep_kinds.iter().any(|one| one.kind.is_none()));
        waiting.extend(used.map(|edge| edge.pkg.as_str()));
    }
    seen
}
