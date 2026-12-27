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

use nucifraga_ports::StoreFailure;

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
pub(super) type Order = fn(&Path) -> Result<(), OpenFailure>;

/// An order that may be cut.
pub(super) type IsDone = fn(&Place) -> bool;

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

/// Puts something else in the place of a folder of a restore, with what it had in another folder, and tries every order.
fn is_damage_for_every_order(folder: &Scratch, name: &str, put: Put, when: &str) {
    let other = Scratch::new();
    let there = folder.path().join("storage").join(name);
    let taken = other.path().join("taken");
    if there.exists() {
        fs::rename(&there, &taken).unwrap();
    } else {
        fs::create_dir(&taken).unwrap();
    }
    put(&there, &taken);
    let before = [folder, &other].map(|it| everything(it.path()));
    // Apart, that directory has something, and nobody looks further.
    let orders = ORDERS.into_iter();
    for (what, order) in orders.filter(|(what, _)| name == "restoring" || *what != "one apart") {
        let (tell, told) = channel();
        let place = folder.path().to_owned();
        thread::spawn(move || tell.send(order(&place)));
        // A pipe would be waited for without an end.
        let told = told.recv_timeout(Duration::from_secs(20));
        let damaged = OpenFailure::LeftByRestore(path(name));
        assert_eq!(told, Ok(Err(damaged)), "{when}, {what}");
        let after = [folder, &other].map(|it| everything(it.path()));
        assert!(after == before, "{when}, {what}: something was touched");
    }
}

/// With all that the orders need, on the true disk.
pub(super) fn copied(place: &Place) -> Scratch {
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
                is_damage_for_every_order(&copied(&place), "restoring", LINK, &when);
                is_damage_for_every_order(&copied(&place), "replaced", LINK, &when);
                tried += 1;
            }
        }
        assert!(tried > 5, "{what}: {tried}");
    }
}

/// An undoing that was cut before what was kept had its other name: `complete` is there, and `restoring` is something else.
#[test]
fn sto_4_11_an_undoing_that_was_cut_goes_through_nothing_in_the_place_of_a_restore() {
    let whole = gone_on();
    assert!(whole.restore(Kept::Prevents).is_ok());
    whole.go_on();
    let mut tried = 0;
    for calls in 0.. {
        let place = whole.again();
        place.disk.put(Fault::Cut(calls));
        let is_done = place.undo().is_ok();
        place.disk.put(Fault::None);
        if is_done {
            break;
        }
        if place.has("storage/replaced/complete") {
            for (kind, put) in [("a pipe", PIPE), ("a file", FILE), ("a link", LINK)] {
                let when = format!("{kind}, {calls} calls");
                is_damage_for_every_order(&copied(&place), "restoring", put, &when);
                tried += 1;
            }
        }
    }
    assert!(tried > 0);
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
            is_damage_for_every_order(&folder, "restoring", put, &format!("{what}, {kind}"));
        }
    }
}

/// Without a restore that was cut the storage is good: it starts and says it, and it can be copied.
#[test]
fn sto_4_10_what_is_no_folder_in_the_place_of_what_is_kept_stops_only_the_orders_of_a_restore() {
    let whole = gone_on();
    for (kind, put) in [("a pipe", PIPE), ("a file", FILE), ("a link", LINK)] {
        let (folder, other) = (copied(&whole), Scratch::new());
        let storage = folder.path().join("storage");
        put(&storage.join("replaced"), other.path());
        fs::write(other.path().join("a"), "of somebody").unwrap();
        let opened = open_as(&storage, SystemDisk, KEY, NEXT_YEAR).unwrap();
        let damaged = StoreFailure::Damaged(path("replaced"));
        assert_eq!(opened.closed, [damaged], "{kind}");
        drop(opened);
        for (what, order) in ORDERS {
            let expected = match what {
                "one apart" => continue,
                "a start" | "a backup" | "a change of key" => Ok(()),
                _ => Err(OpenFailure::Beside(path("replaced"))),
            };
            assert_eq!(order(folder.path()), expected, "{kind}, {what}");
        }
        assert!(fs::symlink_metadata(storage.join("replaced")).is_ok());
        assert_eq!(paths(other.path()), ["a"], "{kind}");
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
