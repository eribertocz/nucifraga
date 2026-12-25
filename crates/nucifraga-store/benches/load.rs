//! How long a backup, its verification, its restore and the next start take with much kept (OPS-3.2, PRF-1.8). Only whoever
//! names it runs it: `cargo bench --bench load -- <objects> <folder>`. With a million objects it is the state of the rule, 10 GB.

/// Their files are in the folder of this one.
mod load {
    pub(crate) mod state;
}

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use load::state::{self, Kept, key, outside, settings};
use nucifraga_store::{
    BackupOrder, Damage, Directory, Place, RestoreOrder, SystemDisk, back_up, restore, verify,
};

type Outcome<T> = Result<T, Box<dyn Error>>;

fn main() -> Outcome<()> {
    let arguments = std::env::args().skip(1).filter(|one| one != "--bench");
    let arguments: Vec<String> = arguments.collect();
    let [objects, folder] = arguments.as_slice() else {
        return Err("give how many objects and a folder that does not exist".into());
    };
    let work = PathBuf::from(folder);
    fs::create_dir(&work)?;
    let kept = timed("invented", || {
        state::write(&work.join("storage"), objects.parse()?)
    })?;
    println!("{} objects, {} bytes", kept.objects, kept.bytes);
    measure(&work, kept)?;
    Ok(fs::remove_dir_all(work)?)
}

fn measure(work: &Path, kept: Kept) -> Outcome<()> {
    let storage = work.join("storage");
    let source = work.join("backup");
    let key = key()?;
    let order = BackupOrder {
        storage: storage.clone(),
        key: &key,
        destination: source.clone(),
        damage: Damage::Stops,
    };
    let made = timed("backup", || {
        back_up(&order, outside(SystemDisk)?).map_err(|failure| format!("{failure:?}").into())
    })?;
    if made.size < kept.bytes {
        return Err("the backup has less than what was kept".into());
    }
    // There may not be room for three of them.
    fs::remove_dir_all(&storage)?;
    timed("verify-backup", || {
        let verified = verify(&source, Box::new(SystemDisk));
        verified
            .map(drop)
            .map_err(|failure| format!("{failure:?}").into())
    })?;
    let order = RestoreOrder {
        source,
        key: &key,
        place: Place::Storage {
            path: storage.clone(),
            kept: nucifraga_store::Kept::Prevents,
        },
    };
    timed("restore", || {
        let restored = restore(&order, outside(SystemDisk)?);
        restored
            .map(drop)
            .map_err(|failure| format!("{failure:?}").into())
    })?;
    timed("start", || {
        let opened = Directory::open(settings(&storage)?, outside(SystemDisk)?);
        opened
            .map(drop)
            .map_err(|failure| format!("{failure:?}").into())
    })
}

fn timed<T>(what: &str, act: impl FnOnce() -> Outcome<T>) -> Outcome<T> {
    let begun = Instant::now();
    let done = act()?;
    println!("{what}: {:.1} seconds", begun.elapsed().as_secs_f64());
    Ok(done)
}
