//! `NOTICES`: what is delivered from others, with its licence. It is written by `cargo xtask notices`, never by hand.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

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

/// A library of others that is inside the program.
#[derive(Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct Delivered {
    pub(crate) name: String,
    pub(crate) version: String,
    /// As its author wrote it.
    pub(crate) license: String,
    /// Where its files are in this computer.
    pub(crate) folder: PathBuf,
}

impl Delivered {
    fn of(package: &Package) -> Self {
        let manifest = Path::new(&package.manifest_path);
        Self {
            name: package.name.clone(),
            version: package.version.clone(),
            license: package
                .license
                .clone()
                .unwrap_or_else(|| "see its files".to_owned()),
            folder: manifest.parent().unwrap_or(manifest).to_owned(),
        }
    }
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
    let lines: Vec<String> = delivered(repository, None)?
        .iter()
        .map(|one| format!("- {} {}: {}\n", one.name, one.version, one.license))
        .collect();
    let introduction = if lines.is_empty() {
        "Nothing of others is delivered yet.\n"
    } else {
        "It is delivered with these libraries, each one with its licence:\n\n"
    };
    Ok(format!("{BEGINNING}{introduction}{}", lines.concat()))
}

/// The libraries of others that are inside the program, in the order of their names: those of a system, as the compiler names
/// it, or those of all. It fails if Cargo cannot say them.
pub(crate) fn delivered(
    repository: &Repository,
    target: Option<&str>,
) -> Result<Vec<Delivered>, Problem> {
    let mut command = process::cargo(repository.root());
    command.args([
        "metadata",
        "--locked",
        "--format-version=1",
        "--all-features",
    ]);
    if let Some(target) = target {
        command.args(["--filter-platform", target]);
    }
    let text = process::read(&mut command)?;
    let metadata: Metadata =
        serde_json::from_str(&text).map_err(|error| Problem::new("cargo metadata", error))?;
    let brought = brought(&metadata);
    let mut delivered: Vec<Delivered> = metadata
        .packages
        .iter()
        .filter(|package| package.source.is_some() && brought.contains(package.id.as_str()))
        .map(Delivered::of)
        .collect();
    delivered.sort();
    Ok(delivered)
}

/// Whether what this crate builds is delivered: those of the service, and the separate verifier.
fn is_delivered(manifest: &str) -> bool {
    let manifest = manifest.replace('\\', "/");
    manifest.contains("/crates/") || manifest.ends_with("/verify/Cargo.toml")
}

/// What the crates of the product bring, without what is only for tests or for building.
fn brought(metadata: &Metadata) -> BTreeSet<&str> {
    let nodes: BTreeMap<&str, &Node> = metadata
        .resolve
        .nodes
        .iter()
        .map(|node| (node.id.as_str(), node))
        .collect();
    let mut waiting: Vec<&str> = metadata
        .packages
        .iter()
        .filter(|one| one.source.is_none() && is_delivered(&one.manifest_path))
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
