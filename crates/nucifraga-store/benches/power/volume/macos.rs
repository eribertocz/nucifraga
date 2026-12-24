//! APFS, by a disk image.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread::sleep;
use std::time::{Duration, Instant};

use super::{MEBIBYTES, run};
use crate::Outcome;

pub(super) const EXTENSION: &str = "dmg";
/// How long the system may take to let go of a disk.
const LIMIT: Duration = Duration::from_secs(60);

pub(super) struct Attached {
    /// `/dev/disk<n>`, on which the disk of APFS itself is.
    disk: String,
}

pub(super) fn format(image: &Path) -> Outcome<()> {
    let size = format!("{MEBIBYTES}m");
    let options = [
        "-ov",
        "-size",
        &size,
        "-fs",
        "APFS",
        "-volname",
        "nucifraga",
    ];
    run(hdiutil("create").args(options).arg(image)).map(drop)
}

pub(super) fn attach(image: &Path, work: &Path) -> Outcome<(PathBuf, Attached)> {
    let folder = work.join("mounted");
    fs::create_dir_all(&folder)?;
    let options = ["-nobrowse", "-noverify", "-owners", "on", "-mountpoint"];
    let said = run(hdiutil("attach").arg(image).args(options).arg(&folder))?;
    let disk = said
        .split_whitespace()
        .find(|word| word.starts_with("/dev/disk"));
    let disk = disk.ok_or("hdiutil does not say which disk it is")?;
    let disk = disk.to_owned();
    Ok((folder, Attached { disk }))
}

/// On APFS a copy is a clone, which is of one instant.
pub(super) fn copy(image: &Path, _: &Attached, copy: &Path) -> io::Result<()> {
    fs::copy(image, copy).map(drop)
}

/// The system looks by itself at each new volume, and meanwhile it does not let go of its disk. It is waited for. The
/// copies are already made.
pub(super) fn detach(image: &Path, _: &Path, attached: &Attached) -> Outcome<()> {
    let begun = Instant::now();
    loop {
        let detached = run(hdiutil("detach").arg("-force").arg(&attached.disk));
        let Err(busy) = detached else {
            return Ok(());
        };
        let name = image.file_name().unwrap_or_default().to_string_lossy();
        if !run(&mut hdiutil("info"))?.contains(&*name) {
            return Ok(());
        }
        if begun.elapsed() > LIMIT {
            return Err(busy);
        }
        sleep(Duration::from_millis(200));
    }
}

fn hdiutil(order: &str) -> Command {
    let mut command = Command::new("hdiutil");
    command.arg(order);
    command
}
