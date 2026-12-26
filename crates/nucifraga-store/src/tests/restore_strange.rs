//! What is no folder of the storage in the place of `restoring` (STO-4.13): the only copy of a part of what there was may be behind
//! it, so nobody opens it, and nobody moves nor deletes anything as if no restore had been cut.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::Command;
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

use super::forgetful::Fault;
use super::invented::{Chance, KEY, Scratch, key, paths};
use super::owned::open_as;
use super::restore::gone_on;
use super::state::{NEXT_YEAR, Place, outside, state_on};
use crate::layout::path;
use crate::{
    BackupFailure, BackupOrder, ChangeFailure, Damage, Kept, KeyChange, OpenFailure, Place as Into,
    RestoreFailure, RestoreOrder, SystemDisk, back_up, change_key, keep, restore, undo,
};

/// What puts something else in a place. The folder is that of somebody else.
type Put = fn(&Path, &Path);

const LINK: Put = |place, other| symlink(other, place).unwrap();
const FILE: Put = |place, _| fs::write(place, "of somebody").unwrap();
const PIPE: Put = |place, _| {
    let made = Command::new("mkfifo").arg(place).status();
    assert!(made.unwrap().success());
};

/// Something that is asked of a storage of the true disk, in the folder of a test.
type Order = fn(&Path) -> Result<(), OpenFailure>;

/// An order that may be cut.
type IsDone = fn(&Place) -> bool;

fn restored(folder: &Path, place: Into) -> Result<(), OpenFailure> {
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

const ORDERS: [(&str, Order); 8] = [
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
fn everything(folder: &Path) -> BTreeMap<String, Option<Vec<u8>>> {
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

/// Puts something else in the place of `restoring`, with what it had in another folder, and tries every order.
fn is_damage_for_every_order(folder: &Scratch, put: Put, when: &str) {
    let other = Scratch::new();
    let restoring = folder.path().join("storage/restoring");
    let taken = other.path().join("taken");
    if restoring.exists() {
        fs::rename(&restoring, &taken).unwrap();
    } else {
        fs::create_dir(&taken).unwrap();
    }
    put(&restoring, &taken);
    let before = [folder, &other].map(|it| everything(it.path()));
    for (what, order) in ORDERS {
        let (tell, told) = channel();
        let place = folder.path().to_owned();
        thread::spawn(move || tell.send(order(&place)));
        // A pipe would be waited for without an end.
        let told = told.recv_timeout(Duration::from_secs(20));
        let damaged = OpenFailure::Damaged(path("restoring"));
        assert_eq!(told, Ok(Err(damaged)), "{when}, {what}");
        let after = [folder, &other].map(|it| everything(it.path()));
        assert!(after == before, "{when}, {what}: something was touched");
    }
}

/// With all that the orders need, on the true disk.
fn copied(place: &Place) -> Scratch {
    let scratch = place.disk.copied();
    fs::write(scratch.path().join("new.key"), "3c".repeat(32)).unwrap();
    scratch
}

#[test]
fn sto_4_13_what_is_no_folder_in_the_place_of_a_restore_is_damage_and_nothing_is_lost() {
    let first = gone_on();
    let second = first.again();
    assert!(second.restore(Kept::Prevents).is_ok());
    second.go_on();
    let cuts: [(&str, &Place, IsDone); 3] = [
        ("a restore", &first, |place| {
            place.restore(Kept::Prevents).is_ok()
        }),
        ("another one", &second, |place| {
            place.restore(Kept::Stays).is_ok()
        }),
        ("an undoing", &second, |place| place.undo().is_ok()),
    ];
    for (what, whole, order) in cuts {
        let mut tried = 0;
        for calls in 0.. {
            let place = whole.again();
            place.disk.put(Fault::Cut(calls));
            let is_done = order(&place);
            place.disk.put(Fault::None);
            if is_done {
                break;
            }
            // In every moment, from when it says that it is complete.
            if place.has("storage/restoring/complete") {
                let when = format!("{what}, {calls} calls");
                is_damage_for_every_order(&copied(&place), LINK, &when);
                tried += 1;
            }
        }
        assert!(tried > 5, "{what}: {tried}");
    }
}

/// Also where no restore was cut: nobody knows it without opening it.
#[test]
fn sto_4_13_a_pipe_a_file_or_a_link_in_the_place_of_a_restore_is_never_opened() {
    let whole = gone_on();
    let empty = Place::empty();
    for (what, place) in [("a storage", &whole), ("a new one", &empty)] {
        for (kind, put) in [("a pipe", PIPE), ("a file", FILE), ("a link", LINK)] {
            let folder = copied(place);
            if what == "a new one" {
                copy(&whole, &folder);
            }
            is_damage_for_every_order(&folder, put, &format!("{what}, {kind}"));
        }
    }
}

/// The backup, for the orders that read one.
fn copy(whole: &Place, folder: &Scratch) {
    let from = whole.disk.copied();
    fs::rename(from.path().join("backup"), folder.path().join("backup")).unwrap();
}

/// The way out: in another folder a backup is restored all the same, and what is damaged stays as it is.
#[test]
fn sto_4_11_a_restore_apart_works_although_that_of_the_storage_is_damaged() {
    let whole = gone_on();
    for put in [PIPE, FILE, LINK] {
        let (folder, other) = (copied(&whole), Scratch::new());
        put(&folder.path().join("storage/restoring"), other.path());
        let before = everything(&folder.path().join("storage"));
        let apart = folder.path().join("apart");
        assert_eq!(restored(folder.path(), Into::Apart(apart.clone())), Ok(()));
        assert!(state_on(&SystemDisk, &apart) == whole.state("backup"));
        assert!(open_as(&apart, SystemDisk, KEY, NEXT_YEAR).is_ok());
        assert!(everything(&folder.path().join("storage")) == before);
    }
}
