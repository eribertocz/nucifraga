//! NTFS, by a virtual disk.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use super::{MEBIBYTES, run};
use crate::Outcome;

pub(super) const EXTENSION: &str = "vhd";
/// Where it is mounted. The system remembers it by the disk and its place in it, which all the copies share.
const FOLDER: &str = r"V:\";
/// A virtual disk of fixed size is what the disk has and, after it, these bytes that describe it.
const DESCRIPTION: usize = 512;

pub(super) struct Attached {
    /// `\\.\PhysicalDrive<n>`.
    disk: String,
    description: [u8; DESCRIPTION],
}

pub(super) fn format(image: &Path) -> Outcome<()> {
    if image.exists() {
        fs::remove_file(image)?;
    }
    // Nothing else of the system makes a virtual disk without installing a part of it. It takes its orders from a file.
    let orders = image.with_extension("txt");
    let file = image.display();
    fs::write(
        &orders,
        format!("create vdisk file=\"{file}\" maximum={MEBIBYTES} type=fixed"),
    )?;
    run(Command::new("diskpart").arg("/s").arg(&orders))?;
    powershell(
        image,
        "Mount-DiskImage -ImagePath $image > $null
        $disk = (Get-DiskImage -ImagePath $image).Number
        Initialize-Disk -Number $disk -PartitionStyle MBR
        New-Partition -DiskNumber $disk -UseMaximumSize -DriveLetter V > $null
        Format-Volume -DriveLetter V -FileSystem NTFS > $null
        Dismount-DiskImage -ImagePath $image > $null",
    )
    .map(drop)
}

/// The system shows the volume some time after the disk, and it is waited for.
pub(super) fn attach(image: &Path, _: &Path) -> Outcome<(PathBuf, Attached)> {
    let content = fs::read(image)?;
    let description = content.last_chunk::<DESCRIPTION>();
    let description = *description.ok_or("the virtual disk has no description")?;
    let number = powershell(
        image,
        "Mount-DiskImage -ImagePath $image > $null
        $disk = (Get-DiskImage -ImagePath $image).Number
        if ((Get-Disk -Number $disk).IsOffline) { Set-Disk -Number $disk -IsOffline $false }
        $limit = (Get-Date).AddSeconds(60)
        while (-not [IO.Directory]::Exists('V:\\')) {
            if ((Get-Date) -gt $limit) { throw 'its volume does not appear' }
            $part = Get-Partition -DiskNumber $disk -ErrorAction SilentlyContinue
            if ($part -and -not $part.DriveLetter) { $part | Set-Partition -NewDriveLetter V }
            Start-Sleep -Milliseconds 100
        }
        $disk",
    )?;
    let disk = format!(r"\\.\PhysicalDrive{}", number.trim());
    Ok((PathBuf::from(FOLDER), Attached { disk, description }))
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

pub(super) fn detach(image: &Path, _: &Path, _: &Attached) -> Outcome<()> {
    let orders = "Dismount-DiskImage -ImagePath $image > $null
        $limit = (Get-Date).AddSeconds(60)
        while ([IO.Directory]::Exists('V:\\')) {
            if ((Get-Date) -gt $limit) { throw 'its volume does not go' }
            Start-Sleep -Milliseconds 100
        }";
    powershell(image, orders).map(drop)
}

/// It ends at the first order that fails. `$image` is the file of the disk.
fn powershell(image: &Path, orders: &str) -> Outcome<String> {
    let image = image.display();
    let orders = format!("$ErrorActionPreference = 'Stop'\n$image = '{image}'\n{orders}");
    run(Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-Command", &orders]))
}
