//! Where each crate is and on whom it depends (ARC-2.1).

use std::collections::BTreeSet;
use std::path::Path;

use serde::Deserialize;

use super::order::Order;
use super::verifier;
use crate::finding::Finding;
use crate::problem::Problem;
use crate::process;
use crate::repository::Repository;

/// A crate of the workspace, as Cargo tells it.
#[derive(Deserialize)]
pub(crate) struct Member {
    pub(crate) name: String,
    /// The whole path of its `Cargo.toml`.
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
    src_path: String,
}

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Member>,
}

/// The only crates that are of no layer, because nothing of them is delivered.
const TOOLS: [&str; 2] = ["xtask", "nucifraga-libraries"];

impl Member {
    pub(crate) fn is_tool(&self) -> bool {
        TOOLS.contains(&self.name.as_str())
    }

    /// Its `Cargo.toml`, from the root.
    pub(crate) fn manifest(&self) -> String {
        format!("{}/Cargo.toml", self.folder())
    }

    /// Its only place: `crates/<name>`, or that of its tool or of the separate verifier.
    fn folder(&self) -> String {
        match self.name.as_str() {
            "xtask" => "xtask".to_owned(),
            "nucifraga-libraries" => "xtask/nucifraga-libraries".to_owned(),
            verifier::NAME => verifier::FOLDER.to_owned(),
            name => format!("crates/{name}"),
        }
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

pub(crate) fn check_crates(order: &Order, members: &[Member], root: &Path) -> Vec<Finding> {
    let mut findings = verifier::check(members);
    for member in members {
        findings.extend(misplaced(member, root));
        if member.is_tool() || member.name == verifier::NAME {
            continue;
        }
        let Some(layer) = order.layer_of(&member.name) else {
            findings.push(Finding::new(
                "ARC-2.1",
                &member.name,
                "this crate is not in architecture/order.toml",
            ));
            continue;
        };
        findings.extend(inner(order, member, layer));
    }
    findings
}

/// A folder with another name would be of no crate: nobody would build it, and no check would know it.
pub(crate) fn check_folders(order: &Order, files: &[String]) -> Vec<Finding> {
    let inside = files
        .iter()
        .filter_map(|path| path.strip_prefix("crates/")?.split_once('/'));
    let folders: BTreeSet<&str> = inside.map(|(folder, _)| folder).collect();
    let unknown = folders
        .into_iter()
        .filter(|folder| order.layer_of(folder).is_none());
    let reason = "a folder of crates/ has the name of a crate of architecture/order.toml";
    unknown
        .map(|folder| Finding::new("ARC-2.1", format!("crates/{folder}"), reason))
        .collect()
}

/// The other checks know a crate by its folder, so the folder has its name and all its code.
fn misplaced(member: &Member, root: &Path) -> Vec<Finding> {
    let folder = member.folder();
    let whole = format!("{}/{folder}/", root.display()).replace('\\', "/");
    let paths = std::iter::once(&member.manifest_path)
        .chain(member.targets.iter().map(|target| &target.src_path));
    let outside = paths.map(|path| path.replace('\\', "/")).filter(|path| {
        let inside = path.strip_prefix(&whole);
        inside.is_none_or(|inside| inside.split('/').any(|part| part == ".."))
    });
    outside
        .map(|path| {
            Finding::new(
                "ARC-2.1",
                &member.name,
                format!("{path} is not inside {folder}, its only place"),
            )
        })
        .collect()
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
