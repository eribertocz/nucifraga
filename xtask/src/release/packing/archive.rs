//! The archive of each platform: its files at the root, and the same bytes each time (DEL-1.4, THR-4.6).

use std::fs;
use std::path::Path;
use std::process::Command;

use super::tools::{Packed, gzip, lay_out, tar};
use crate::problem::Problem;
use crate::process;
use crate::release::files::problem;
use crate::release::platforms::{Platform, System};

/// Packs these files, which have no folders, in `to`. `work` is a folder that it may empty.
pub(super) fn pack(
    platform: &Platform,
    files: &[Packed],
    instant: u64,
    work: &Path,
    to: &Path,
) -> Result<(), Problem> {
    let laid = work.join("archive");
    lay_out(&laid, files, instant)?;
    let names: Vec<&str> = files.iter().map(|file| file.path.as_str()).collect();
    let packed = match platform.system {
        System::Windows => zipped(&laid, &names, work)?,
        System::Linux | System::Macos => {
            let packed = work.join("archive.tar");
            let mut tar = tar(&laid, instant, "0");
            tar.arg("--create").arg("--file").arg(&packed).args(&names);
            process::read(&mut tar)?;
            gzip(&packed)?
        }
    };
    fs::rename(&packed, to).map_err(|error| problem(to, error))
}

/// `zip` writes the local hour, and adds to a file that is already there.
fn zipped(laid: &Path, names: &[&str], work: &Path) -> Result<std::path::PathBuf, Problem> {
    let packed = work.join("archive.zip");
    if packed.exists() {
        fs::remove_file(&packed).map_err(|error| problem(&packed, error))?;
    }
    let mut zip = Command::new("zip");
    zip.current_dir(laid)
        .env("TZ", "UTC")
        .args(["-X", "-9", "--quiet"])
        .arg(&packed)
        .args(names);
    process::read(&mut zip)?;
    Ok(packed)
}
