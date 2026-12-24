//! Who depends on whom (ARC-2.1) and who names each library that is delivered (ARC-2.3).

use std::collections::BTreeMap;

use serde::Deserialize;

use super::order::Order;
use crate::finding::Finding;
use crate::problem::Problem;
use crate::process;
use crate::repository::Repository;
use crate::source::{Source, reads};

/// A crate of the workspace, as Cargo tells it.
#[derive(Deserialize)]
pub(crate) struct Member {
    pub(crate) name: String,
    manifest_path: String,
    pub(crate) dependencies: Vec<Dependency>,
    pub(crate) targets: Vec<Target>,
}

/// What a crate names in its `Cargo.toml`.
#[derive(Deserialize)]
pub(crate) struct Dependency {
    pub(crate) name: String,
    /// Where it comes from. A crate of this repository has none.
    pub(crate) source: Option<String>,
    pub(crate) req: String,
    kind: Option<String>,
}

impl Dependency {
    /// Whether nothing of it is delivered: only the tests of the crate use it.
    pub(crate) fn is_only_for_tests(&self) -> bool {
        self.kind.as_deref() == Some("dev")
    }
}

/// What Cargo builds of a crate.
#[derive(Deserialize)]
pub(crate) struct Target {
    pub(crate) kind: Vec<String>,
}

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Member>,
}

impl Member {
    /// Whether it is a tool of the repository and not a part of the product: it is in no layer.
    pub(crate) fn is_tool(&self) -> bool {
        let path = self.manifest_path.replace('\\', "/");
        path.split('/')
            .rev()
            .skip(1)
            .take(2)
            .any(|part| part == "xtask")
    }
}

/// Every crate of the workspace. It fails if Cargo cannot read it.
pub(crate) fn read_members(repository: &Repository) -> Result<Vec<Member>, Problem> {
    let text = process::read(process::cargo(repository.root()).args([
        "metadata",
        "--no-deps",
        "--format-version=1",
    ]))?;
    let metadata: Metadata =
        serde_json::from_str(&text).map_err(|error| Problem::new("cargo metadata", error))?;
    Ok(metadata.packages)
}

pub(crate) fn check_crates(order: &Order, members: &[Member], sources: &[Source]) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut named: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for member in members.iter().filter(|member| !member.is_tool()) {
        let name = member.name.as_str();
        let Some(layer) = order.layer_of(name) else {
            findings.push(Finding::new(
                "ARC-2.1",
                name,
                "this crate is not in architecture/order.toml",
            ));
            continue;
        };
        findings.extend(inner(order, member, layer));
        for dependency in member
            .dependencies
            .iter()
            .filter(|one| one.source.is_some() && !one.is_only_for_tests())
        {
            let library = dependency.name.as_str();
            let shared = order.shared.iter().find(|one| one.library == library);
            if shared.is_some_and(|shared| shared.admits(name, layer)) {
                continue;
            }
            let crates = named.entry(library).or_default();
            if shared.is_some() {
                findings.push(Finding::new(
                    "ARC-2.3",
                    name,
                    format!("architecture/order.toml does not let it name `{library}`"),
                ));
            } else if !crates.contains(&name) {
                crates.push(name);
            }
        }
    }
    for (library, crates) in named.iter().filter(|(_, crates)| crates.len() > 1) {
        findings.push(Finding::new(
            "ARC-2.3",
            *library,
            format!("more than one crate names it: {}", crates.join(", ")),
        ));
    }
    findings.extend(check_only(order, sources));
    findings
}

/// The crates of this repository that it names have to be of a lower layer.
fn inner(order: &Order, member: &Member, layer: u8) -> Vec<Finding> {
    let mut findings = Vec::new();
    for dependency in member
        .dependencies
        .iter()
        .filter(|one| one.source.is_none())
    {
        let reason = match order.layer_of(&dependency.name) {
            Some(other) if other < layer => continue,
            Some(other) => format!(
                "of layer {layer}, depends on {} of layer {other}",
                dependency.name
            ),
            None => format!("depends on {}, which is in no layer", dependency.name),
        };
        findings.push(Finding::new("ARC-2.1", &member.name, reason));
    }
    findings
}

/// The part of a shared library that a crate may name.
fn check_only(order: &Order, sources: &[Source]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for shared in &order.shared {
        let library = shared.library.replace('-', "_");
        for (owner, module) in &shared.only {
            for source in sources.iter().filter(|one| one.owner() == Some(owner)) {
                let tokens: Vec<_> = source.tokens.iter().collect();
                for (at, token) in tokens.iter().enumerate() {
                    if reads(&tokens, at, &[&library])
                        && !reads(&tokens, at, &[&library, "::", module])
                    {
                        findings.push(Finding::new(
                            "ARC-2.3",
                            format!("{}:{}", source.path, token.line),
                            format!(
                                "of `{library}` this crate may name only `{library}::{module}`"
                            ),
                        ));
                    }
                }
            }
        }
    }
    findings
}
