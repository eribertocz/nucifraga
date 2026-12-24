//! When each version was published, as the index of crates.io says it.
//!
//! Cargo keeps in its folder what it read of the index, one file for each library, with one object of JSON for each
//! version. It is read from there, so that nothing here speaks with the network.

use std::fs;
use std::path::PathBuf;

use serde::Deserialize;

use super::age::Day;
use crate::problem::Problem;
use crate::process;
use crate::repository::Repository;

/// What Cargo keeps of the index.
pub(crate) struct Index {
    folder: PathBuf,
}

/// A version in the index.
#[derive(Deserialize)]
pub(super) struct Published {
    pub(super) vers: String,
    pubtime: Option<String>,
    #[serde(default)]
    pub(super) yanked: bool,
}

impl Published {
    /// It is not known for what Cargo read long ago, or for an index that does not say it.
    pub(super) fn day(&self) -> Option<Day> {
        Day::read(self.pubtime.as_deref()?)
    }
}

impl Index {
    pub(crate) fn new(folder: impl Into<PathBuf>) -> Self {
        Self {
            folder: folder.into(),
        }
    }

    /// The index that Cargo brings up to date for this repository, with every library of its lock.
    /// It fails without network, or if the folder of Cargo is not where Cargo says.
    pub(crate) fn of_cargo(repository: &Repository, home: PathBuf) -> Result<Self, Problem> {
        // It resolves everything again without writing it, and so reads the index of every library.
        process::read(process::cargo(repository.root()).args(["update", "--dry-run", "--quiet"]))?;
        let indexes = home.join("registry").join("index");
        let place = indexes.display().to_string();
        let entries = fs::read_dir(&indexes).map_err(|error| Problem::new(&place, error))?;
        let mut names: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| {
                path.file_name()
                    .is_some_and(|name| name.to_string_lossy().starts_with("index.crates.io-"))
            })
            .collect();
        names.sort();
        let folder = names
            .pop()
            .ok_or_else(|| Problem::new(place, "Cargo keeps no index of crates.io"))?;
        Ok(Self::new(folder.join(".cache")))
    }

    /// Every version of a library. It fails if Cargo did not read that library.
    pub(super) fn versions(&self, library: &str) -> Result<Vec<Published>, Problem> {
        let path = self.folder.join(place(library));
        let content =
            fs::read(&path).map_err(|error| Problem::new(path.display().to_string(), error))?;
        let objects = content
            .split(|byte| *byte == 0)
            .filter(|part| part.starts_with(b"{"));
        objects
            .map(|part| serde_json::from_slice(part).map_err(|error| Problem::new(library, error)))
            .collect()
    }
}

/// The path that the index gives to a name: `se/rd/serde`, `3/t/two`, `1/a`.
fn place(library: &str) -> PathBuf {
    let name = library.to_lowercase();
    let part = |from: usize, to: usize| name.get(from..to).unwrap_or_default().to_owned();
    let folders = match name.len() {
        length @ (1 | 2) => vec![length.to_string()],
        3 => vec!["3".to_owned(), part(0, 1)],
        _ => vec![part(0, 2), part(2, 4)],
    };
    folders.into_iter().chain([name]).collect()
}
