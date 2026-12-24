//! ext4, by the loop device.

use std::fs::{self, File};
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::{MEBIBYTES, run};
use crate::Outcome;

pub(super) const EXTENSION: &str = "ext4";

pub(super) struct Attached;

pub(super) fn format(image: &Path) -> Outcome<()> {
    format_with(image, &[])
}

pub(super) fn format_with(image: &Path, options: &[&str]) -> Outcome<()> {
    let file = File::create(image)?;
    file.set_len(u64::from(MEBIBYTES) << 20)?;
    let owner = file.metadata()?;
    let owner = format!("root_owner={}:{}", owner.uid(), owner.gid());
    run(Command::new("mkfs.ext4")
        .args(["-q", "-F", "-E", &owner])
        .args(options)
        .arg(image))
    .map(drop)
}

pub(super) fn attach(image: &Path, work: &Path) -> Outcome<(PathBuf, Attached)> {
    let folder = work.join("mounted");
    fs::create_dir_all(&folder)?;
    run(Command::new("sudo")
        .args(["mount", "-o", "loop"])
        .args([image, &folder]))?;
    Ok((folder, Attached))
}

/// The loop device writes in the file what it receives, and any reader of the file sees it.
pub(super) fn copy(image: &Path, _: &Attached, copy: &Path) -> io::Result<()> {
    fs::copy(image, copy).map(drop)
}

pub(super) fn detach(_: &Path, folder: &Path, _: &Attached) -> Outcome<()> {
    run(Command::new("sudo").arg("umount").arg(folder)).map(drop)
}
