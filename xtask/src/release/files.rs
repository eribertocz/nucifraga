//! Files and folders of work.

use std::fs;
use std::path::{Path, PathBuf};

use crate::problem::Problem;

/// An empty folder with this path. What an earlier turn left in it goes away.
pub(super) fn empty(path: &Path) -> Result<PathBuf, Problem> {
    if path.exists() {
        fs::remove_dir_all(path).map_err(|error| problem(path, error))?;
    }
    fs::create_dir_all(path).map_err(|error| problem(path, error))?;
    Ok(path.to_owned())
}

pub(super) fn read(path: &Path) -> Result<Vec<u8>, Problem> {
    fs::read(path).map_err(|error| problem(path, error))
}

pub(super) fn write(path: &Path, content: impl AsRef<[u8]>) -> Result<(), Problem> {
    fs::write(path, content).map_err(|error| problem(path, error))
}

pub(super) fn size(path: &Path) -> Result<u64, Problem> {
    fs::metadata(path)
        .map(|about| about.len())
        .map_err(|error| problem(path, error))
}

/// The names of what is in a folder, in their order.
pub(super) fn names(folder: &Path) -> Result<Vec<String>, Problem> {
    let mut names = Vec::new();
    for entry in fs::read_dir(folder).map_err(|error| problem(folder, error))? {
        let entry = entry.map_err(|error| problem(folder, error))?;
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    Ok(names)
}

pub(super) fn problem(path: &Path, reason: impl std::fmt::Display) -> Problem {
    Problem::new(path.display().to_string(), reason)
}
