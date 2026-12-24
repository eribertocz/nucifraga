//! A file system of its own, in a file that the system takes for a disk.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(target_os = "linux")]
use linux as system;
#[cfg(target_os = "macos")]
use macos as system;
#[cfg(windows)]
use windows as system;

use crate::Outcome;

const MEBIBYTES: u32 = 64;

/// It is mounted from when it is made until it is closed.
pub(crate) struct Volume {
    image: PathBuf,
    folder: PathBuf,
    attached: system::Attached,
}

impl Volume {
    pub(crate) fn create(work: &Path) -> Outcome<Self> {
        let image = work.join(format!("volume.{}", system::EXTENSION));
        system::format(&image)?;
        Self::attach(image, work)
    }

    /// Mounts an image, as the system does when it starts again. No other one is mounted then: all the copies of one say
    /// that they are the same disk.
    pub(crate) fn attach(image: PathBuf, work: &Path) -> Outcome<Self> {
        let (folder, attached) = system::attach(&image, work)?;
        Ok(Self {
            image,
            folder,
            attached,
        })
    }

    pub(crate) fn folder(&self) -> &Path {
        &self.folder
    }

    /// Copies what the disk has received until now, below the file system.
    pub(crate) fn copy(&self, number: usize) -> io::Result<PathBuf> {
        let copy = self
            .image
            .with_file_name(format!("cut-{number}.{}", system::EXTENSION));
        system::copy(&self.image, &self.attached, &copy)?;
        Ok(copy)
    }

    pub(crate) fn close(&self) -> Outcome<()> {
        system::detach(&self.image, &self.folder, &self.attached)
    }
}

/// Gives what it writes. Any end that is not good is an error, with all that it said.
fn run(command: &mut Command) -> Outcome<String> {
    let ended = command.output()?;
    let said = String::from_utf8_lossy(&ended.stdout).into_owned();
    if ended.status.success() {
        return Ok(said);
    }
    let error = String::from_utf8_lossy(&ended.stderr);
    Err(format!("{command:?}: {}\n{said}{error}", ended.status).into())
}
