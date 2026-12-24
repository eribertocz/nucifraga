//! NTFS, by a virtual disk.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use super::{MEBIBYTES, Outcome, run};

pub(super) const EXTENSION: &str = "vhd";
const LETTER: &str = "V";
/// A virtual disk of fixed size is what the disk has and, after it, these bytes that describe it.
const DESCRIPTION: usize = 512;

pub(super) struct Attached {
    disk: String,
    description: [u8; DESCRIPTION],
}

pub(super) fn format(image: &Path) -> Outcome<()> {
    if image.exists() {
        fs::remove_file(image)?;
    }
    let file = image.display();
    diskpart(&[
        &format!("create vdisk file=\"{file}\" maximum={MEBIBYTES} type=fixed"),
        "attach vdisk",
        "create partition primary",
        "format fs=ntfs quick",
        &format!("assign letter={LETTER}"),
        "detach vdisk",
    ])
}

pub(super) fn attach(image: &Path, _: &Path) -> Outcome<(PathBuf, Attached)> {
    let content = fs::read(image)?;
    let description = content.last_chunk::<DESCRIPTION>();
    let description = *description.ok_or("the virtual disk has no description")?;
    let file = image.display().to_string();
    // The system remembers the letter by the disk and its place in it, which all the copies share.
    diskpart(&[
        &format!("select vdisk file=\"{file}\""),
        "attach vdisk",
        "select partition 1",
        &format!("assign letter={LETTER} noerr"),
    ])?;
    let number = format!("(Get-DiskImage -ImagePath '{file}').Number");
    let number = run(Command::new("powershell").args(["-NoProfile", "-Command", &number]))?;
    let disk = format!(r"\\.\PhysicalDrive{}", number.trim());
    let folder = PathBuf::from(format!(r"{LETTER}:\"));
    Ok((folder, Attached { disk, description }))
}

/// The file is of the system while the disk is mounted, so the disk itself is read, below the file system.
pub(super) fn copy(_: &Path, attached: &Attached, copy: &Path) -> io::Result<()> {
    let mut disk = File::open(&attached.disk)?;
    let mut copy = File::create(copy)?;
    let mut part = vec![0; 1 << 20];
    for _ in 0..MEBIBYTES {
        disk.read_exact(&mut part)?;
        copy.write_all(&part)?;
    }
    copy.write_all(&attached.description)
}

pub(super) fn detach(image: &Path, _: &Path) -> Outcome<()> {
    let select = format!("select vdisk file=\"{}\"", image.display());
    diskpart(&[&select, "detach vdisk"])
}

/// It takes its orders from a file, and ends at the first one that fails.
fn diskpart(orders: &[&str]) -> Outcome<()> {
    let script = std::env::temp_dir().join("nucifraga-diskpart.txt");
    fs::write(&script, orders.join("\r\n"))?;
    run(Command::new("diskpart").arg("/s").arg(&script)).map(drop)
}
