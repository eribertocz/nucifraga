//! `Cargo.lock`: each version with its hash (TEC-4.2).

use serde::Deserialize;

use crate::architecture::Member;
use crate::finding::Finding;
use crate::problem::Problem;
use crate::repository::Repository;

const PATH: &str = "Cargo.lock";
const REGISTRY: &str = "registry+https://github.com/rust-lang/crates.io-index";

/// Every library with the version that is used.
#[derive(Deserialize)]
pub(crate) struct Lock {
    #[serde(default)]
    pub(super) package: Vec<Locked>,
}

/// A library at one version.
#[derive(Clone, Deserialize)]
pub(crate) struct Locked {
    pub(super) name: String,
    pub(super) version: String,
    source: Option<String>,
    checksum: Option<String>,
}

impl Lock {
    /// It fails, naming the file, if it is not there or has another shape.
    pub(crate) fn read(repository: &Repository) -> Result<Self, Problem> {
        repository.read_toml(PATH)
    }

    /// Those that come from outside.
    pub(super) fn libraries(&self) -> impl Iterator<Item = &Locked> {
        self.package.iter().filter(|one| one.source.is_some())
    }
}

/// What has no source is a crate of this repository, and nothing else.
pub(crate) fn check_hashes(lock: &Lock, members: &[Member]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for local in lock.package.iter().filter(|one| one.source.is_none()) {
        if !members.iter().any(|member| member.name == local.name) {
            let place = format!("{PATH}, {} {}", local.name, local.version);
            findings.push(Finding::new(
                "TEC-4.2",
                place,
                "it has no source, and it is not a crate of this repository",
            ));
        }
    }
    for library in lock.libraries() {
        let place = format!("{PATH}, {} {}", library.name, library.version);
        if library.source.as_deref() != Some(REGISTRY) {
            findings.push(Finding::new(
                "TEC-4.2",
                place,
                "it does not come from crates.io",
            ));
        } else if library.checksum.is_none() {
            findings.push(Finding::new("TEC-4.2", place, "it has no hash"));
        }
    }
    findings
}
