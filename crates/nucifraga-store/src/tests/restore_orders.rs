//! Every order that touches a storage, and the start, on the true disk: to compare what they say and what they leave.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use super::invented::{Chance, KEY, Scratch, key, paths};
use super::owned::open_as;
use super::state::{NEXT_YEAR, Place, outside};
use crate::{
    BackupFailure, BackupOrder, ChangeFailure, Damage, Kept, KeyChange, OpenFailure, Place as Into,
    RestoreFailure, RestoreOrder, SystemDisk, back_up, change_key, keep, restore, undo,
};

/// Something that is asked of a storage of the true disk, in the folder of a test.
pub(super) type Order = fn(&Path) -> Result<(), OpenFailure>;

/// An order that may be cut.
pub(super) type IsDone = fn(&Place) -> bool;

pub(super) fn restored(folder: &Path, place: Into) -> Result<(), OpenFailure> {
    let order = RestoreOrder {
        source: folder.join("backup"),
        key: &key(KEY),
        place,
    };
    restored_or(
        restore(&order, outside(SystemDisk))
            .map(drop)
            .map_err(|it| it.reason),
    )
}

/// Why the storage was not used. No order is refused for another reason here.
fn restored_or(done: Result<(), RestoreFailure>) -> Result<(), OpenFailure> {
    done.map_err(|reason| match reason {
        RestoreFailure::Storage(failure) => failure,
        reason => panic!("{reason:?}"),
    })
}

fn in_the_storage(folder: &Path, kept: Kept) -> Result<(), OpenFailure> {
    let path = folder.join("storage");
    restored(folder, Into::Storage { path, kept })
}

pub(super) const ORDERS: [(&str, Order); 8] = [
    ("a restore", |folder| in_the_storage(folder, Kept::Prevents)),
    ("another one", |folder| in_the_storage(folder, Kept::Stays)),
    ("one apart", |folder| {
        restored(folder, Into::Apart(folder.join("storage")))
    }),
    ("an undoing", |folder| {
        let undone = undo(folder.join("storage"), &key(KEY), outside(SystemDisk));
        restored_or(undone.map(drop).map_err(|it| it.reason))
    }),
    ("an acceptance", |folder| {
        let accepted = keep(folder.join("storage"), outside(SystemDisk));
        restored_or(accepted.map(drop).map_err(|it| it.reason))
    }),
    ("a start", |folder| {
        open_as(&folder.join("storage"), SystemDisk, KEY, NEXT_YEAR).map(drop)
    }),
    ("a backup", |folder| {
        let order = BackupOrder {
            storage: folder.join("storage"),
            key: &key(KEY),
            destination: folder.join("another-backup"),
            damage: Damage::Stays,
        };
        back_up(&order, outside(SystemDisk))
            .map(drop)
            .map_err(|reason| match reason {
                BackupFailure::Storage(failure) => failure,
                reason => panic!("{reason:?}"),
            })
    }),
    ("a change of key", |folder| {
        let change = KeyChange {
            storage: folder.join("storage"),
            from: &key(KEY),
            to: &key(0x3c),
            file: &folder.join("new.key"),
            damage: Damage::Stays,
        };
        let changed = change_key(&change, Box::new(SystemDisk), Box::new(Chance));
        changed.map_err(|reason| match reason {
            ChangeFailure::Storage(failure) => failure,
            reason => panic!("{reason:?}"),
        })
    }),
];

/// All that there is, but the locks, which whoever begins makes. What is no file is only named.
pub(super) fn everything(folder: &Path) -> BTreeMap<String, Option<Vec<u8>>> {
    let mut paths = paths(folder);
    paths.retain(|path| !["storage/lock", "storage/copying"].contains(&path.as_str()));
    let read = |path: String| {
        let place = folder.join(&path);
        let is_file = fs::symlink_metadata(&place).unwrap().is_file();
        let content = is_file.then(|| fs::read(&place).unwrap());
        (path, content)
    };
    paths.into_iter().map(read).collect()
}

/// With all that the orders need, on the true disk.
pub(super) fn copied(place: &Place) -> Scratch {
    let scratch = place.disk.copied();
    fs::write(scratch.path().join("new.key"), "3c".repeat(32)).unwrap();
    scratch
}
