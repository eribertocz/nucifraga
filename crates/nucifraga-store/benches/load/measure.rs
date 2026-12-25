//! The time of each command over a state of a size.

use std::fs;
use std::path::Path;
use std::time::Instant;

use nucifraga_store::{
    BackupOrder, Damage, Directory, Place, RestoreOrder, SystemDisk, back_up, restore, verify,
};

use super::state::{self, key, outside, settings};
use crate::Outcome;

/// Does it all in a folder that does not exist, and takes it away.
pub(crate) fn measure(work: &Path, objects: usize) -> Outcome<()> {
    fs::create_dir(work)?;
    let storage = work.join("storage");
    let kept = timed("invented", || state::write(&storage, objects))?;
    println!("{} objects, {} bytes", kept.objects, kept.bytes);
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
    println!("the backup has {} bytes", made.size);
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
