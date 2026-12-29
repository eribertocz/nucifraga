//! `complete` in the two folders of a restore (STO-4.11): it is read in both before anything is moved or deleted, and what it says
//! is the same for the start and for every order.

use std::fs;
use std::path::Path;
use std::sync::OnceLock;

use super::forgetful::{Fault, ForgetfulDisk};
use super::invented::{KEY, Scratch, key};
use super::owned::open_as;
use super::restore::gone_on;
use super::restore_orders::{IsDone, ORDERS, copied, everything};
use super::state::{NEXT_YEAR, Place};
use crate::cipher::InstallationKey;
use crate::files::Files;
use crate::layout::{COPYING, LOCK, path};
use crate::lock::Lock;
use crate::{
    BackupFailure, ChangeFailure, Damage, Disk, Kept, KeyChange, Moment, OpenFailure,
    RestoreFailure, change_key,
};

/// What each order and the start say, and that nothing was touched.
pub(super) fn is_said_by_everyone(
    folder: &Scratch,
    expected: &OpenFailure,
    is_apart_too: bool,
    when: &str,
) {
    let before = everything(folder.path());
    for (what, order) in ORDERS {
        // Apart, what is not a restore of this kind that was cut is only something that is there.
        if what == "one apart" && !is_apart_too {
            continue;
        }
        let told = order(folder.path());
        assert_eq!(told, Err(expected.clone()), "{when}, {what}");
        assert!(
            everything(folder.path()) == before,
            "{when}, {what}: something was touched"
        );
    }
}

fn in_both() -> OpenFailure {
    OpenFailure::LeftByRestore(path("replaced/complete"))
}

/// Once restored, and what there is is no longer what the backup has.
fn once_restored() -> Place {
    let place = gone_on();
    assert!(place.restore(Kept::Prevents).is_ok());
    place.go_on();
    place
}

const FOLDERS: [&str; 2] = ["restoring", "replaced"];

/// A restore that was cut while `complete` was there.
struct CutRestore {
    disk: ForgetfulDisk,
    /// The one that has `complete`.
    folder: &'static str,
    when: String,
}

/// Each moment of each restore that is cut while `complete` is there, with the folder that has it. They are made once for all the
/// tests, and each test has its own copy of each one, as the cut left it, in its own folder.
pub(super) fn cuts(mut with: impl FnMut(&Place, &'static str, &str)) {
    static CUTS: OnceLock<Vec<CutRestore>> = OnceLock::new();
    let own = Place::empty();
    for cut in CUTS.get_or_init(all_cuts) {
        let place = own.with(cut.disk.within(own.scratch.path()));
        with(&place, cut.folder, &cut.when);
    }
}

fn all_cuts() -> Vec<CutRestore> {
    let mut cuts = Vec::new();
    let [first, second] = [gone_on(), once_restored()];
    let orders: [(&str, &Place, IsDone); 3] = [
        ("a restore", &first, |place| {
            place.restore(Kept::Prevents).is_ok()
        }),
        ("another one", &second, |place| {
            place.restore(Kept::Stays).is_ok()
        }),
        ("an undoing", &second, |place| place.undo().is_ok()),
    ];
    for (what, whole, order) in orders {
        let mut tried = Vec::new();
        for calls in 0.. {
            let place = whole.again();
            place.disk.put(Fault::Cut(calls));
            let is_done = order(&place);
            place.disk.put(Fault::None);
            if is_done {
                break;
            }
            let mut folders = FOLDERS.into_iter();
            let has = |folder: &&str| place.has(&format!("storage/{folder}/complete"));
            if let Some(folder) = folders.find(has) {
                cuts.push(CutRestore {
                    disk: place.disk,
                    folder,
                    when: format!("{what}, {calls} calls"),
                });
                tried.push(calls);
            }
        }
        assert!(tried.len() > 5, "{what}: {tried:?}");
    }
    cuts
}

fn mark(folder: &Path, of: &str) -> std::path::PathBuf {
    folder.join("storage").join(of).join("complete")
}

/// After an undoing that was cut, `restoring` is the only copy of what there was.
#[test]
fn sto_4_11_two_marks_are_damage_and_nothing_is_touched() {
    let mut is_of_undoing = false;
    cuts(|place, folder, when| {
        let good = place.read(&format!("storage/{folder}/complete"));
        is_of_undoing = is_of_undoing || folder == "replaced";
        let copy = copied(place);
        for other in [&b"x"[..], &good] {
            for one in FOLDERS {
                fs::create_dir_all(copy.path().join("storage").join(one)).unwrap();
                if one != folder {
                    fs::write(mark(copy.path(), one), other).unwrap();
                }
            }
            is_said_by_everyone(&copy, &in_both(), true, when);
        }
    });
    assert!(is_of_undoing);
}

/// The disk also refuses any one of the calls: it is never taken for a restore that was cut and that somebody ends.
#[test]
fn sto_4_11_two_marks_are_not_touched_either_if_the_disk_fails_once() {
    let whole = once_restored();
    whole.write("storage/restoring/mine", "the only one");
    whole.write("storage/restoring/complete", "undo\n-\nmine\n");
    whole.write("storage/replaced/complete", "x");
    let [present, coming, kept] =
        ["storage", "storage/restoring", "storage/replaced"].map(|one| whole.state(one));
    let orders: [fn(&Place) -> bool; 5] = [
        |place| place.restore(Kept::Stays).is_ok(),
        |place| place.undo().is_ok(),
        |place| place.keep().is_ok(),
        |place| place.restore_apart("storage").is_ok(),
        |place| open_as(&place.at("storage"), place.disk.clone(), KEY, NEXT_YEAR).is_ok(),
    ];
    for (number, order) in orders.into_iter().enumerate() {
        for calls in 0.. {
            let place = whole.again();
            place.disk.put(Fault::AnyOnce(calls));
            assert!(!order(&place), "order {number}, {calls} calls");
            let has_failed = place.disk.failed();
            place.disk.put(Fault::None);
            let states = ["storage", "storage/restoring", "storage/replaced"];
            let states = states.map(|one| place.state(one));
            assert!(states == [&present, &coming, &kept].map(Clone::clone));
            for name in ["restoring/mine", "restoring/complete", "replaced/complete"] {
                assert!(place.has(&format!("storage/{name}")), "{number}, {calls}");
            }
            if !has_failed {
                assert!(calls > 2, "order {number}");
                break;
            }
        }
    }
}

/// Apart too: `restoring` of the one that was cut there stays.
#[test]
fn sto_4_11_two_marks_are_damage_apart() {
    let place = gone_on();
    for calls in 0.. {
        place.disk.put(Fault::Cut(calls));
        assert!(place.restore_apart("apart").is_err());
        place.disk.put(Fault::None);
        if place.has("apart/restoring/complete") {
            break;
        }
    }
    place.write("apart/replaced/complete", "x");
    let coming = place.state("apart/restoring");
    let refused = Err(RestoreFailure::Storage(in_both()));
    assert_eq!(place.restore_apart("apart"), refused);
    assert!(place.state("apart/restoring") == coming && place.has("apart/restoring/complete"));
}

#[test]
fn sto_4_11_a_damaged_mark_is_said_by_the_copies_and_the_changes_of_key_as_by_the_start() {
    cuts(|place, folder, when| {
        let good = place.read(&format!("storage/{folder}/complete"));
        let more = [&good[..], b"not-there\n"].concat();
        let copy = copied(place);
        for (content, name) in [
            (&b"garbage"[..], "complete"),
            (b"", "complete"),
            (&more, "not-there"),
        ] {
            fs::write(mark(copy.path(), folder), content).unwrap();
            let damaged = OpenFailure::LeftByRestore(path(&format!("{folder}/{name}")));
            is_said_by_everyone(&copy, &damaged, false, when);
        }
    });
}

fn change(place: &Place) -> Result<(), ChangeFailure> {
    place.write("new.key", "3c".repeat(32));
    let [from, to]: [InstallationKey; 2] = [KEY, 0x3c].map(key);
    let change = KeyChange {
        storage: place.at("storage"),
        from: &from,
        to: &to,
        file: &place.at("new.key"),
        damage: Damage::Stays,
    };
    let disk = Box::new(place.disk.clone());
    change_key(&change, disk, Box::new(super::invented::Chance))
}

/// Whoever is moving the names may show them half way: until it ends, nobody says that they are damaged.
#[test]
fn sto_4_11_while_somebody_uses_the_storage_no_mark_is_told_as_damaged() {
    let place = once_restored();
    place.write("storage/restoring/complete", "undo\n-\nnot-there\n");
    let files = Files {
        storage: place.at("storage"),
        sign: LOCK,
        disk: std::sync::Arc::new(place.disk.clone()),
        randomness: std::sync::Arc::new(super::invented::Chance),
    };
    let _locks = [LOCK, COPYING].map(|name| Lock::take(&files, name).unwrap());
    let locked = OpenFailure::Locked;
    let copied = place.back_up_on(place.disk.clone(), KEY, "other", Damage::Stays);
    assert_eq!(copied, Err(BackupFailure::Storage(locked.clone())));
    assert_eq!(change(&place), Err(ChangeFailure::Storage(locked.clone())));
    let started = open_as(&place.at("storage"), place.disk.clone(), KEY, NEXT_YEAR);
    assert_eq!(started.map(drop), Err(locked.clone()));
    assert_eq!(place.undo(), Err(RestoreFailure::Storage(locked)));
}

/// From any restore that was cut, whatever the disk refuses once of what is read or written, the next order ends in one whole state.
#[test]
fn sto_4_11_a_restore_that_was_cut_is_ended_whatever_the_disk_refuses_once() {
    let mut moments = 0;
    cuts(|place, folder, when| {
        moments += 1;
        // One moment of each few, and all those of an undoing that has not its other name: each one goes through every call.
        if moments % 16 != 1 && folder == "restoring" {
            return;
        }
        let ended = place.again();
        let start = |place: &Place| {
            let opened = open_as(&place.at("storage"), place.disk.clone(), KEY, NEXT_YEAR);
            opened.map(drop)
        };
        assert_eq!(start(&ended), Ok(()), "{when}");
        let expected = ended.state("storage");
        assert!(
            when.starts_with("an undoing") || expected == place.state("backup"),
            "{when}"
        );
        for calls in 0.. {
            let place = place.again();
            place.disk.put(Fault::AnyOnce(calls));
            start(&place).unwrap_or_default();
            let has_failed = place.disk.failed();
            place.disk.put(Fault::None);
            assert_eq!(start(&place), Ok(()), "{when}, then {calls}");
            assert!(place.state("storage") == expected, "{when}, then {calls}");
            if !has_failed {
                break;
            }
        }
    });
}

/// Nobody knows whether it is good, so the disk is what is told.
#[test]
fn sto_4_11_a_mark_that_the_disk_does_not_give_is_said_by_everyone_with_its_path() {
    for folder in FOLDERS {
        let place = once_restored();
        place.write(&format!("storage/{folder}/format"), "nucifraga 1\n");
        place.write(&format!("storage/{folder}/complete"), "undo\n-\nformat\n");
        place.write("new.key", "3c".repeat(32));
        place.disk.put(Fault::Unreadable("complete"));
        let mark = path(&format!("{folder}/complete"));
        let cut = OpenFailure::RestoreCut(Some(mark.clone()));
        let copied = place.back_up_on(place.disk.clone(), KEY, "other", Damage::Stays);
        assert_eq!(copied, Err(BackupFailure::Storage(cut.clone())));
        assert_eq!(change(&place), Err(ChangeFailure::Storage(cut.clone())));
        let started = open_as(&place.at("storage"), place.disk.clone(), KEY, NEXT_YEAR);
        assert_eq!(started.map(drop).err(), Some(cut));
        let refused = Err(RestoreFailure::Refused(Moment::Cut, Some(mark)));
        assert_eq!(place.undo().map(drop), refused);
    }
}

/// Where no restore was cut and only this folder cannot be looked at, nobody says that one was left half done.
#[test]
fn sto_4_11_what_is_kept_and_cannot_be_looked_at_is_not_told_as_a_restore_that_was_cut() {
    let place = once_restored();
    place.write("new.key", "3c".repeat(32));
    place.disk.put(Fault::Closed("storage/replaced"));
    let unseen = OpenFailure::Restoring(path("replaced"));
    let copied = place.back_up_on(place.disk.clone(), KEY, "other", Damage::Stays);
    assert_eq!(copied, Err(BackupFailure::Storage(unseen.clone())));
    assert_eq!(change(&place), Err(ChangeFailure::Storage(unseen.clone())));
    let started = open_as(&place.at("storage"), place.disk.clone(), KEY, NEXT_YEAR);
    assert_eq!(started.map(drop).err(), Some(unseen));
    for (told, moment) in [
        (place.undo().map(drop), Moment::NotRestored),
        (place.keep().map(drop), Moment::NotAccepted),
        (place.restore(Kept::Stays).map(drop), Moment::NotRestored),
    ] {
        let mark = Some(path("replaced/complete"));
        assert_eq!(told, Err(RestoreFailure::Refused(moment, mark)));
    }
}

/// What it does not name would be deleted without a word. The last names of a file are what a disk loses first.
#[test]
fn sto_4_11_a_mark_that_names_less_than_its_folder_has_is_damage() {
    let mut tried = 0;
    cuts(|place, folder, when| {
        let good = String::from_utf8(place.read(&format!("storage/{folder}/complete"))).unwrap();
        let (rest, last) = good.trim_end().rsplit_once('\n').unwrap();
        // Once it is in its place nobody deletes it.
        if !place.has(&format!("storage/{folder}/{last}")) || rest.lines().count() < 3 {
            return;
        }
        let copy = copied(place);
        fs::write(mark(copy.path(), folder), format!("{rest}\n")).unwrap();
        let damaged = OpenFailure::NotOfRestore(path(&format!("{folder}/{last}")));
        is_said_by_everyone(&copy, &damaged, false, when);
        tried += 1;
    });
    assert!(tried > 10, "{tried}");
}

/// Only an undoing begins there: with all the rest right, to obey another word would bring back what is kept.
#[test]
fn sto_4_11_in_what_is_kept_a_mark_that_is_not_of_an_undoing_is_damage() {
    let place = once_restored();
    let hash = String::from_utf8(place.read("backup/backup.sha256")).unwrap();
    place.write("storage/restoring/backup.sha256", &hash);
    let names = ["blobs", "format", "installation", "keys", "streams"].join("\n");
    for word in ["first", "again", "to"] {
        let content = format!("{word}\n{hash}{names}\n");
        place.write("storage/replaced/complete", content);
        let damaged = OpenFailure::LeftByRestore(path("replaced/complete"));
        is_said_by_everyone(&copied(&place), &damaged, false, word);
    }
}

/// A good one of another restore, in the folder of what is kept.
#[test]
fn sto_4_11_the_mark_of_another_restore_is_damage_in_what_is_kept() {
    let place = once_restored();
    place.write("storage/replaced/of-somebody", "mine");
    let hash = String::from_utf8(place.read("backup/backup.sha256")).unwrap();
    let names = ["blobs", "format", "installation", "keys", "streams"].join("\n");
    let content = format!("first\n{hash}{names}\n");
    place.write("storage/replaced/complete", content);
    let damaged = OpenFailure::LeftByRestore(path("replaced/complete"));
    is_said_by_everyone(&copied(&place), &damaged, false, "of another");
}

/// A first one moves there what there is, and would write over what is kept.
#[test]
fn sto_4_11_a_first_restore_never_writes_over_what_is_kept() {
    let place = once_restored();
    for (name, content) in place.state("backup") {
        place.write(&format!("storage/restoring/{name}"), content);
    }
    let hash = String::from_utf8(place.read("backup/backup.sha256")).unwrap();
    place.write("storage/restoring/backup.sha256", &hash);
    let names = ["blobs", "format", "installation", "keys", "streams"].join("\n");
    let content = format!("first\n{hash}{names}\n");
    place.write("storage/restoring/complete", content);
    let damaged = OpenFailure::NotOfRestore(path("blobs"));
    is_said_by_everyone(&copied(&place), &damaged, false, "over what is kept");
}

/// Whether a restore was cut there, if nothing is damaged.
fn is_cut(place: &Place) -> Option<bool> {
    let files = Files {
        storage: place.at("storage"),
        sign: LOCK,
        disk: std::sync::Arc::new(place.disk.clone()),
        randomness: std::sync::Arc::new(super::invented::Chance),
    };
    crate::cut::cut(&files).ok().map(|cut| cut.is_some())
}

/// Also after a cut of the power, that leaves only a part of what was not flushed.
#[test]
fn sto_4_11_no_true_cut_is_taken_for_damage() {
    cuts(|place, _, when| {
        assert_eq!(is_cut(place), Some(true), "{when}");
        for left in super::forgetful::Left::ALL {
            let after = place.with(place.disk.after_a_cut(left));
            assert!(is_cut(&after).is_some(), "{when}, {left:?}");
        }
    });
}

/// Every reader ignores those names (STO-1.4): an undoing that is cut while it writes `complete` leaves one, and the next one
/// writes a good `complete` beside it.
#[test]
fn sto_1_4_what_was_never_whole_beside_a_mark_is_not_damage() {
    cuts(|place, folder, when| {
        place.write(&format!("storage/{folder}/.tmp-00"), "half");
        assert_eq!(is_cut(place), Some(true), "{when}");
    });
}

/// What was kept only comes in from `restoring`: a name that is only in the storage is not one that already came in.
#[test]
fn sto_4_11_a_mark_in_what_is_kept_that_names_what_is_only_in_the_storage_is_damage() {
    let place = once_restored();
    place
        .disk
        .remove(&place.at("storage/replaced/format"))
        .unwrap();
    let names = ["blobs", "format", "installation", "keys", "streams"].join("\n");
    place.write("storage/replaced/complete", format!("undo\n-\n{names}\n"));
    let damaged = OpenFailure::LeftByRestore(path("replaced/format"));
    is_said_by_everyone(&copied(&place), &damaged, false, "only in the storage");
}

/// The restore that was cut is known, although the disk does not say whether there is another `complete`.
#[test]
fn sto_4_11_a_restore_that_was_cut_is_said_although_what_is_kept_cannot_be_looked_at() {
    let mut tried = 0;
    cuts(|place, folder, when| {
        if folder == "replaced" || !place.has("storage/replaced") {
            return;
        }
        tried += 1;
        place.disk.put(Fault::Closed("storage/replaced"));
        let mark = path("replaced/complete");
        let cut = OpenFailure::RestoreCut(Some(mark.clone()));
        let copied = place.back_up_on(place.disk.clone(), KEY, "other", Damage::Stays);
        let expected = Err(BackupFailure::Storage(cut.clone()));
        assert_eq!(copied, expected, "{when}");
        let started = open_as(&place.at("storage"), place.disk.clone(), KEY, NEXT_YEAR);
        assert_eq!(started.map(drop).err(), Some(cut), "{when}");
        for told in [
            place.undo().map(drop),
            place.keep().map(drop),
            place.restore(Kept::Stays).map(drop),
        ] {
            let expected = RestoreFailure::Refused(Moment::Cut, Some(mark.clone()));
            assert_eq!(told, Err(expected), "{when}");
        }
    });
    assert!(tried > 10, "{tried}");
}

/// Only one that says `to` is of a restore apart, whatever else is wrong with it.
#[test]
fn sto_4_11_apart_a_mark_of_another_kind_is_only_something_that_is_there() {
    let place = gone_on();
    let hash = String::from_utf8(place.read("backup/backup.sha256")).unwrap();
    place.write("apart/restoring/backup.sha256", &hash);
    let damaged = OpenFailure::LeftByRestore(path("restoring/nope"));
    for (word, expected) in [
        ("first", RestoreFailure::NotEmpty),
        ("again", RestoreFailure::NotEmpty),
        ("to", RestoreFailure::Storage(damaged)),
    ] {
        let content = format!("{word}\n{hash}nope\n");
        place.write("apart/restoring/complete", content);
        assert_eq!(place.restore_apart("apart"), Err(expected), "{word}");
        assert!(place.has("apart/restoring/complete"));
    }
}
