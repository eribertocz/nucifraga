//! What is done with the programs of Linux: `sha256sum`, `tar`, `gzip` and `chmod`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

use crate::problem::Problem;
use crate::process;
use crate::release::files::{empty, problem, read, write};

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

/// Unpacks a file in a folder that is there. What it leaves belongs to whoever runs it.
pub(super) fn unpack(file: &Path, to: &Path) -> Result<(), Problem> {
    let mut tar = Command::new("tar");
    tar.args(["--extract", "--no-same-owner", "--file"])
        .arg(file);
    process::read(tar.arg("--directory").arg(to))?;
    Ok(())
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
