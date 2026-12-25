//! A restore over what there was, cut in a true file system after each call from when all that comes in is there (STO-4.11). What
//! goes before writes only beside, and the disk in memory of the tests cuts it.

use std::path::Path;
use std::sync::Arc;

use nucifraga_store::{
    BackupOrder, Damage, InstallationKey, Kept, Place, RestoreOrder, SystemDisk, back_up, restore,
};

use super::cuts::{Cut, CuttingDisk, Forgets};
use super::storage::{self, Act, Held};
use super::volume::Volume;
use crate::Outcome;

/// How many calls there were, and the cuts. In each of them has to be the state of the backup.
pub(crate) fn cut(work: &Path) -> Outcome<(usize, Vec<Cut>)> {
    let volume = Arc::new(Volume::create(work)?);
    let directory = storage::open(volume.folder(), SystemDisk, storage::RESERVE)?;
    let mut copied = Held::default();
    for act in [Act::Append(0), Act::Append(1), Act::Keep] {
        act.ask(&directory, copied)?;
        copied = act.after(copied);
    }
    let key = InstallationKey::of_file("0f".repeat(32).as_bytes()).ok_or("it is not a key")?;
    let order = BackupOrder {
        storage: volume.folder().join("storage"),
        key: &key,
        destination: volume.folder().join("backup"),
        damage: Damage::Stops,
    };
    let made = back_up(&order, storage::outside(SystemDisk)?);
    made.map_err(|failure| format!("{failure:?}"))?;
    // So that what there is is not what comes in.
    Act::Append(0).ask(&directory, copied)?;
    drop(directory);

    let disk = CuttingDisk::since(Arc::clone(&volume), Forgets::Nothing, "complete");
    disk.begin(copied, Act::Append(0).after(copied));
    let order = RestoreOrder {
        source: order.destination,
        key: &key,
        place: Place::Storage {
            path: order.storage,
            kept: Kept::Prevents,
        },
    };
    let restored = restore(&order, storage::outside(disk.clone())?);
    restored.map_err(|failure| format!("{failure:?}"))?;
    disk.confirm(copied)?;
    volume.close()?;
    Ok(disk.take_cuts())
}
