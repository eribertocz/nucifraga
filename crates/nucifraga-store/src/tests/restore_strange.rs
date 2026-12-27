//! What is no folder of the storage in the place of `restoring` (STO-4.13): the only copy of a part of what there was may be behind
//! it, so nobody opens it, and nobody moves nor deletes anything as if no restore had been cut.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::Command;
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

use nucifraga_ports::StoreFailure;

use super::forgetful::Fault;
use super::invented::{KEY, Scratch, paths};
use super::owned::open_as;
use super::restore::gone_on;
use super::restore_orders::{IsDone, ORDERS, copied, everything, restored};
use super::state::{NEXT_YEAR, Place, state_on};
use crate::layout::path;
use crate::{Kept, OpenFailure, Place as Into, SystemDisk};

/// What puts something else in a place. The folder is that of somebody else.
type Put = fn(&Path, &Path);

const LINK: Put = |place, other| symlink(other, place).unwrap();
const FILE: Put = |place, _| fs::write(place, "of somebody").unwrap();
const PIPE: Put = |place, _| {
    let made = Command::new("mkfifo").arg(place).status();
    assert!(made.unwrap().success());
};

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
                _ => Err(OpenFailure::InTheWay(path("replaced"))),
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
