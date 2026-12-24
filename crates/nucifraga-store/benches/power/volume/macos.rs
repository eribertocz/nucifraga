//! APFS, by a disk image.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::{MEBIBYTES, Outcome, run};

pub(super) const EXTENSION: &str = "dmg";

pub(super) struct Attached;

pub(super) fn format(image: &Path) -> Outcome<()> {
    let size = format!("{MEBIBYTES}m");
    let options = ["-size", &size, "-fs", "APFS", "-volname", "nucifraga"];
    run(Command::new("hdiutil")
        .arg("create")
        .args(options)
        .arg(image))
    .map(drop)
}

pub(super) fn attach(image: &Path, work: &Path) -> Outcome<(PathBuf, Attached)> {
    let folder = work.join("mounted");
    fs::create_dir_all(&folder)?;
    let options = ["-nobrowse", "-noverify", "-owners", "on", "-mountpoint"];
    run(Command::new("hdiutil")
        .arg("attach")
        .arg(image)
        .args(options)
        .arg(&folder))?;
    Ok((folder, Attached))
}

/// On APFS a copy is a clone, which is of one instant.
pub(super) fn copy(image: &Path, _: &Attached, copy: &Path) -> io::Result<()> {
    fs::copy(image, copy).map(drop)
}

/// By force, because the system itself may be looking at the volume. The copies are already made.
pub(super) fn detach(_: &Path, folder: &Path) -> Outcome<()> {
    run(Command::new("hdiutil")
        .args(["detach", "-force"])
        .arg(folder))
    .map(drop)
}
