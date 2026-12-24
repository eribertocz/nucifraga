//! Cuts the power of a true file system after each call to the disk (STO-1.4), on Linux, macOS and Windows.
//!
//! Each system keeps a file system of its own in a file that it takes for a disk. After each call, what that disk has
//! received until then is copied: it is what would be left if the computer stopped there, because what the system still
//! had in its memory is not in it. Then each copy is mounted, as after a cut, and is looked at.
//!
//! It proves what a system hands to the disk before it confirms. It does not prove that a disk keeps, without power, what it
//! said that it kept.

/// Their files are in the folder of this one.
mod power {
    pub(crate) mod cuts;
    pub(crate) mod volume;
}

use std::error::Error;
use std::fs;
use std::path::Path;

use nucifraga_ports::doubles::CountedRandomness;
use nucifraga_store::{Disk, SystemDisk, place, settle};
use power::cuts::{Cut, CuttingDisk, Forgets};
use power::volume::Volume;

type Outcome<T> = Result<T, Box<dyn Error>>;

/// A short one, that a file system may keep beside its name, and one of many blocks.
const LENGTHS: [usize; 2] = [10, 100_000];
const STORAGE: &str = "storage";

fn main() -> Outcome<()> {
    let work = std::env::temp_dir().join(format!("nucifraga-power-{}", std::process::id()));
    fs::create_dir(&work)?;
    for forgets in Forgets::ALL {
        let cuts = write(&work, forgets)?;
        // To see that a disk that forgets is noticed, its last cut is enough: by then all was confirmed.
        let passed_over = match forgets {
            Forgets::Nothing => 0,
            _ => cuts.len().saturating_sub(1),
        };
        let mut faults = Vec::new();
        for cut in cuts.iter().skip(passed_over) {
            let found = Volume::attach(cut.image.clone(), &work)?;
            faults.extend(faults_of(cut, &found.folder().join(STORAGE)));
            found.close()?;
        }
        println!(
            "a disk that forgets {forgets:?}: {} cuts, {} faults",
            cuts.len(),
            faults.len()
        );
        for fault in &faults {
            println!("  {fault}");
        }
        match (forgets, faults.is_empty()) {
            (Forgets::Nothing, false) => return Err("this system loses what it confirmed".into()),
            (Forgets::ToFlush, true) => {
                return Err("nothing is lost without flushing: these cuts prove nothing".into());
            }
            _ => {}
        }
        for cut in cuts {
            fs::remove_file(cut.image)?;
        }
    }
    Ok(fs::remove_dir_all(&work)?)
}

/// Writes in a new volume, and gives a cut for each call to its disk.
fn write(work: &Path, forgets: Forgets) -> Outcome<Vec<Cut>> {
    let volume = Volume::create(work)?;
    let storage = volume.folder().join(STORAGE);
    fs::create_dir(&storage)?;
    let disk = CuttingDisk::new(&volume, forgets);
    let randomness = CountedRandomness::default();
    // The folder of the storage itself is made by whoever opens it: here it is only the place.
    SystemDisk.flush_folder(volume.folder())?;
    for inside in ["streams/mission/m1", "streams/mission/m2"] {
        settle(&disk, &storage, inside)?;
        for length in LENGTHS {
            let name = length.to_string();
            place(
                &disk,
                &randomness,
                (&storage.join(inside), &name),
                &content(length),
            )?;
            disk.confirm(format!("{inside}/{name}"))?;
        }
    }
    let cuts = disk.into_cuts();
    volume.close()?;
    Ok(cuts)
}

fn content(length: usize) -> Vec<u8> {
    b"nucifraga".iter().copied().cycle().take(length).collect()
}

/// What was confirmed and is not there, and what is there and is not whole.
fn faults_of(cut: &Cut, storage: &Path) -> Vec<String> {
    let mut faults = Vec::new();
    for inside in ["streams/mission/m1", "streams/mission/m2"] {
        for length in LENGTHS {
            let path = format!("{inside}/{length}");
            let fault = match fs::read(storage.join(&path)) {
                Ok(read) if read == content(length) => continue,
                Ok(_) => "is not whole",
                Err(_) if cut.confirmed.contains(&path) => "was confirmed and is not there",
                Err(_) => continue,
            };
            faults.push(format!("after {}: {path} {fault}", cut.call));
        }
    }
    faults
}
