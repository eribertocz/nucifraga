//! Folders of work, and what is done with the programs of the system: `sha256sum`, `tar`, `gzip` and `zip`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

use crate::problem::Problem;
use crate::process;

/// What is in a file that is packed.
pub(super) struct Packed {
    /// Its path, with `/`.
    pub(super) path: String,
    pub(super) content: Vec<u8>,
    pub(super) mode: Mode,
}

/// What may be done with a packed file.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Mode {
    Read,
    Run,
}

impl Packed {
    /// A file that is only read, with the content of another one.
    pub(super) fn read(path: &str, from: &Path) -> Result<Self, Problem> {
        Ok(Self {
            path: path.to_owned(),
            content: read(from)?,
            mode: Mode::Read,
        })
    }
}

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

/// The SHA-256 of a file, in lower case.
pub(super) fn sha256(path: &Path) -> Result<String, Problem> {
    let said = process::read(Command::new("sha256sum").arg(path))?;
    let digest = said.split_whitespace().next().unwrap_or_default();
    Ok(digest.to_owned())
}

/// Writes these files in an empty folder, all of them of the same instant.
pub(super) fn lay_out(folder: &Path, files: &[Packed], instant: u64) -> Result<(), Problem> {
    empty(folder)?;
    let instant = SystemTime::UNIX_EPOCH
        .checked_add(Duration::from_secs(instant))
        .ok_or_else(|| problem(folder, "the instant of the commit is out of the calendar"))?;
    for file in files {
        let path = folder.join(&file.path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| problem(parent, error))?;
        }
        write(&path, &file.content)?;
        let opened = fs::File::options().append(true).open(&path);
        opened
            .and_then(|opened| opened.set_modified(instant))
            .map_err(|error| problem(&path, error))?;
        let mode = match file.mode {
            Mode::Read => "644",
            Mode::Run => "755",
        };
        process::read(Command::new("chmod").arg(mode).arg(&path))?;
    }
    Ok(())
}

/// A call to `tar` whose result says nothing of this computer: only names, contents and what may be done with them.
pub(super) fn tar(folder: &Path, instant: u64, owner: &str) -> Command {
    let mut tar = Command::new("tar");
    tar.args(["--format=ustar", "--no-recursion", "--numeric-owner"])
        .arg(format!("--mtime=@{instant}"))
        .arg(format!("--owner={owner}"))
        .arg(format!("--group={owner}"))
        .arg("--directory")
        .arg(folder);
    tar
}

/// Compresses a file into `<file>.gz`, without its name nor its date.
pub(super) fn gzip(path: &Path) -> Result<PathBuf, Problem> {
    process::read(
        Command::new("gzip")
            .args(["--best", "--no-name", "--force"])
            .arg(path),
    )?;
    let mut compressed = path.as_os_str().to_owned();
    compressed.push(".gz");
    Ok(PathBuf::from(compressed))
}
