//! What the product takes from others (TEC-2, TEC-4).

mod advisories;
mod age;
mod closed_list;
mod index;
mod lock;
mod notices;

pub(crate) use advisories::check_advisories;
pub(crate) use age::{Day, check_abandoned, check_ages};
pub(crate) use closed_list::{check_exact, check_own_work, check_single_crate, compare_libraries};
pub(crate) use index::Index;
pub(crate) use lock::{Lock, check_hashes};
#[cfg(target_os = "linux")]
pub(crate) use notices::{Delivered, delivered};
pub(crate) use notices::{check_notices, write_notices};

use serde::Deserialize;

use crate::problem::Problem;
use crate::repository::Repository;

/// What `Cargo.toml` of the root says for the whole workspace.
#[derive(Deserialize)]
pub(crate) struct Manifest {
    workspace: Workspace,
}

#[derive(Deserialize)]
struct Workspace {
    #[serde(default)]
    dependencies: toml::Table,
    #[serde(default)]
    metadata: Metadata,
}

#[derive(Default, Deserialize)]
struct Metadata {
    #[serde(default, rename = "security-fix")]
    security_fixes: Vec<SecurityFix>,
}

/// A version that does not wait its 7 days, because it corrects a failure of security (TEC-4.2).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SecurityFix {
    library: String,
    version: String,
    notice: String,
}

impl Manifest {
    /// It fails, naming the file, if the root has no workspace.
    pub(crate) fn read(repository: &Repository) -> Result<Self, Problem> {
        repository.read_toml("Cargo.toml")
    }

    /// The workspace that an earlier commit had. It fails if its text has another shape.
    pub(crate) fn of_text(text: &str) -> Result<Self, Problem> {
        toml::from_str(text).map_err(|error| Problem::new("Cargo.toml", error))
    }

    fn version_of(&self, library: &str) -> Option<&str> {
        self.libraries()
            .find(|(name, _)| *name == library)
            .map(|(_, version)| version)
    }

    /// Each direct library with the version that is asked for.
    fn libraries(&self) -> impl Iterator<Item = (&str, &str)> {
        self.workspace.dependencies.iter().map(|(name, value)| {
            let version = value.as_str().or_else(|| value.get("version")?.as_str());
            (name.as_str(), version.unwrap_or_default())
        })
    }

    fn security_fixes(&self) -> &[SecurityFix] {
        &self.workspace.metadata.security_fixes
    }
}

#[cfg(test)]
pub(crate) use advisories::VERSION;

#[cfg(test)]
mod tests;
