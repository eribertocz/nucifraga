//! Cuts the power of a true file system after each call to the disk (STO-1.4), and fills it (STO-1.10), on Linux, macOS and
//! Windows.
//!
//! Each system keeps a file system of its own in a file that it takes for a disk. After each call, what that disk has
//! received until then is copied: it is what would be left if the computer stopped there, because what the system still
//! had in its memory is not in it. Then each copy is mounted, as after a cut, and the storage in it is opened.
//!
//! It proves what a system hands to the disk before it confirms. It does not prove that a disk keeps, without power, what
//! it said that it kept.

/// Their files are in the folder of this one.
mod power {
    pub(crate) mod cuts;
    pub(crate) mod full;
    pub(crate) mod restored;
    pub(crate) mod storage;
    pub(crate) mod volume;
}

use std::error::Error;
use std::fs;
use std::path::Path;
use std::sync::Arc;

use power::cuts::{Cut, CuttingDisk, Forgets};
use power::storage::{self, Held};
use power::volume::Volume;

type Outcome<T> = Result<T, Box<dyn Error>>;

fn main() -> Outcome<()> {
    let work = std::env::temp_dir().join(format!("nucifraga-power-{}", std::process::id()));
    fs::create_dir(&work)?;
    power::full::only_the_last_acts(&work)?;
    println!("a full disk takes only the last acts");
    for forgets in Forgets::ALL {
        let (calls, cuts) = write(&work, forgets)?;
        let faults = faults_of(&cuts, &work)?;
        let (different, count) = (cuts.len(), faults.len());
        println!(
            "a disk that forgets {forgets:?}: {calls} cuts, and {count} of the {different} different ones lost something"
        );
        for fault in &faults {
            println!("  {fault}");
        }
        match (forgets, faults.is_empty()) {
            (Forgets::Nothing, false) => return Err("this system loses what it confirmed".into()),
            (Forgets::ToFlushFolders | Forgets::ToFlush, true) => {
                return Err(
                    "nothing is lost without flushing the folders: these cuts prove nothing".into(),
                );
            }
            _ => {}
        }
        for cut in cuts {
            fs::remove_file(cut.image)?;
        }
    }
    let (calls, cuts) = power::restored::cut(&work)?;
    let faults = faults_of(&cuts, &work)?;
    let (different, count) = (cuts.len(), faults.len());
    println!(
        "a restore: {calls} cuts, and {count} of the {different} different ones mixed or lost something"
    );
    if !faults.is_empty() {
        return Err(faults.join("\n").into());
    }
    Ok(fs::remove_dir_all(&work)?)
}

/// What is wrong in each cut, once it is mounted again.
fn faults_of(cuts: &[Cut], work: &Path) -> Outcome<Vec<String>> {
    let mut faults = Vec::new();
    for cut in cuts {
        let found = Volume::attach(cut.image.clone(), work)?;
        faults.extend(fault_of(cut, found.folder()));
        found.close()?;
    }
    Ok(faults)
}

/// Writes in a new volume, whose disk is cut after each act that it confirmed and, if it forgets nothing, after each call.
///
/// The system also writes by itself after some time, and then what a disk forgot is not missing. So a disk that forgets
/// is not cut only once.
fn write(work: &Path, forgets: Forgets) -> Outcome<(usize, Vec<Cut>)> {
    let volume = Arc::new(Volume::create(work)?);
    let disk = CuttingDisk::new(Arc::clone(&volume), forgets);
    let directory = storage::open(volume.folder(), disk.clone(), storage::RESERVE)?;
    let mut held = Held::default();
    for act in storage::ACTS {
        let next = act.after(held);
        disk.begin(held, next);
        act.ask(&directory, held)?;
        disk.confirm(next)?;
        held = next;
    }
    drop(directory);
    volume.close()?;
    Ok(disk.take_cuts())
}

/// What the storage says after a cut, if it is neither what was confirmed nor that with what was being written.
fn fault_of(cut: &Cut, folder: &Path) -> Option<String> {
    let found = storage::open(folder, nucifraga_store::SystemDisk, storage::RESERVE)
        .and_then(|directory| Held::look(&directory));
    match found {
        Ok(found) if cut.admitted.contains(&found) => None,
        found => Some(format!(
            "after {}: {found:?}, and not one of {:?}",
            cut.call, cut.admitted
        )),
    }
}
