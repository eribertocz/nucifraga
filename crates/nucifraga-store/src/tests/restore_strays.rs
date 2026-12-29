//! What a restore that was cut did not put there, and a `complete` of another backup (STO-4.11).

use std::fs;
use std::path::Path;

use super::forgetful::Fault;
use super::invented::{KEY, Scratch};
use super::owned::open_as;
use super::restore::gone_on;
use super::restore_marks::{cuts, is_said_by_everyone};
use super::restore_orders::{ORDERS, Order, copied};
use super::state::{NEXT_YEAR, Place, state_on};
use crate::layout::path;
use crate::{Disk, Moment, OpenFailure, RestoreFailure, SystemDisk};

/// What the browser of files of a system leaves in the folders that it shows.
const STRAY: &str = ".DS_Store";

fn start(folder: &Path) -> Result<(), OpenFailure> {
    let storage = folder.join("storage");
    open_as(&storage, SystemDisk, KEY, NEXT_YEAR).map(drop)
}

/// With what is not of the restore out of there, an order ends it as if it had never been there.
fn is_ended_without(folder: &Scratch, stray: &Path, cut: &Place, order: Order, when: &str) {
    let expected = if when.starts_with("an undoing") {
        let ended = copied(cut);
        assert_eq!(start(ended.path()), Ok(()), "{when}");
        state_on(&SystemDisk, &ended.path().join("storage"))
    } else {
        cut.state("backup")
    };
    let moved = folder.path().join("moved");
    fs::rename(stray, &moved).unwrap();
    assert_eq!(order(folder.path()), Ok(()), "{when}");
    let state = state_on(&SystemDisk, &folder.path().join("storage"));
    assert!(state == expected, "{when}");
    assert_eq!(fs::read(moved).unwrap(), b"mine", "{when}");
}

#[test]
fn sto_4_11_what_a_cut_restore_does_not_name_is_told_and_without_it_the_restore_ends_whole() {
    cuts(|place, folder, when| {
        let copy = copied(place);
        let stray = copy.path().join("storage").join(folder).join(STRAY);
        fs::write(&stray, "mine").unwrap();
        let told = OpenFailure::NotOfRestore(path(&format!("{folder}/{STRAY}")));
        is_said_by_everyone(&copy, &told, false, when);
        is_ended_without(&copy, &stray, place, start, when);
    });
}

/// While what there was is being moved to `replaced`, which may still not be there.
#[test]
fn sto_4_11_what_is_in_two_places_is_told_and_without_it_the_restore_ends_whole() {
    let mut tried = 0;
    cuts(|place, folder, when| {
        let mark = place.read(&format!("storage/{folder}/complete"));
        let mark = String::from_utf8(mark).unwrap();
        let mut names = mark.lines().skip(2);
        let is_waiting = names.all(|name| place.has(&format!("storage/restoring/{name}")));
        if !mark.starts_with("first\n") || !is_waiting {
            return;
        }
        tried += 1;
        let copy = copied(place);
        let storage = copy.path().join("storage");
        fs::create_dir_all(storage.join("replaced")).unwrap();
        let stray = storage.join(STRAY);
        let kept = storage.join("replaced").join(STRAY);
        fs::write(&kept, "of before").unwrap();
        fs::write(&stray, "mine").unwrap();
        // What the restore moved is not what somebody left there later.
        let told = OpenFailure::NotOfRestore(path(STRAY));
        is_said_by_everyone(&copy, &told, false, when);
        is_ended_without(&copy, &stray, place, start, when);
        assert_eq!(fs::read(kept).unwrap(), b"of before", "{when}");
    });
    assert!(tried > 5, "{tried}");
}

/// Both delete the present state, so what is moved out has to be out of the folder of the data: whoever does what the text says
/// loses nothing. With the start, `sto_4_11_what_a_cut_restore_does_not_name_is_told_and_without_it_the_restore_ends_whole`.
#[test]
fn sto_4_11_what_is_moved_out_of_the_data_is_untouched_when_the_present_state_is_deleted() {
    let mut tried = 0;
    cuts(|place, folder, when| {
        let mut deleting = ORDERS.into_iter().filter(|(what, _)| {
            ["another one", "an undoing"].contains(what) && when.starts_with(what)
        });
        let Some((_, order)) = deleting.next() else {
            return;
        };
        let copy = copied(place);
        let storage = copy.path().join("storage");
        fs::write(storage.join(folder).join(STRAY), "mine").unwrap();
        let Err(OpenFailure::NotOfRestore(told)) = order(copy.path()) else {
            panic!("{when}: it is not told");
        };
        is_ended_without(&copy, &storage.join(told.as_str()), place, order, when);
        tried += 1;
    });
    assert!(tried > 10, "{tried}");
}

/// To move something would not end the restore, so nobody is told to do it.
#[test]
fn sto_4_11_what_is_missing_is_told_before_what_has_to_be_moved() {
    cuts(|place, folder, when| {
        let mark = format!("storage/{folder}/complete");
        let more = [&place.read(&mark)[..], b"not-there\n"].concat();
        let copy = copied(place);
        fs::write(copy.path().join(&mark), more).unwrap();
        let stray = copy.path().join("storage").join(folder).join(STRAY);
        fs::write(stray, "mine").unwrap();
        let missing = OpenFailure::LeftByRestore(path(&format!("{folder}/not-there")));
        assert_eq!(start(copy.path()), Err(missing), "{when}");
    });
}

/// Only what is of a backup has an index, so an undoing never deletes one without a word.
#[test]
fn sto_4_11_an_index_that_an_undoing_does_not_name_is_told() {
    let mut folders = Vec::new();
    cuts(|place, folder, when| {
        if !when.starts_with("an undoing") || folders.contains(&folder) {
            return;
        }
        folders.push(folder);
        for name in ["backup.json", "backup.sha256"] {
            let copy = copied(place);
            let stray = copy.path().join("storage").join(folder).join(name);
            fs::write(&stray, "mine").unwrap();
            let told = OpenFailure::NotOfRestore(path(&format!("{folder}/{name}")));
            is_said_by_everyone(&copy, &told, false, when);
            is_ended_without(&copy, &stray, place, start, when);
        }
    });
    assert_eq!(folders, ["replaced", "restoring"]);
}

/// What makes `complete` and the index disagree. It is given `restoring`.
type Harm = fn(&Path);

const HARMS: [(&str, Harm); 7] = [
    ("another mark", |restoring| {
        let mark = fs::read_to_string(restoring.join("complete")).unwrap();
        let hash = mark.lines().nth(1).unwrap();
        let other = mark.replace(hash, &"a".repeat(64));
        fs::write(restoring.join("complete"), other).unwrap();
    }),
    ("another index", |restoring| {
        let other = format!("{}\n", "a".repeat(64));
        fs::write(restoring.join("backup.sha256"), other).unwrap();
    }),
    ("no line feed", |restoring| {
        let hash = fs::read_to_string(restoring.join("backup.sha256")).unwrap();
        fs::write(restoring.join("backup.sha256"), hash.trim_end()).unwrap();
    }),
    ("a space for the line feed", |restoring| {
        let hash = fs::read_to_string(restoring.join("backup.sha256")).unwrap();
        fs::write(restoring.join("backup.sha256"), hash.replace('\n', " ")).unwrap();
    }),
    ("more than the hash", |restoring| {
        let hash = fs::read_to_string(restoring.join("backup.sha256")).unwrap();
        fs::write(restoring.join("backup.sha256"), format!("{hash}\n")).unwrap();
    }),
    ("no hash", |restoring| {
        fs::remove_file(restoring.join("backup.sha256")).unwrap();
    }),
    ("a folder in its place", |restoring| {
        fs::remove_file(restoring.join("backup.sha256")).unwrap();
        fs::create_dir(restoring.join("backup.sha256")).unwrap();
    }),
];

#[test]
fn sto_4_11_the_mark_of_another_backup_is_damage_and_nothing_is_touched() {
    let mut tried = 0;
    cuts(|place, _, when| {
        if when.starts_with("an undoing") {
            return;
        }
        // Nothing is touched, so to put back what the harm changed is enough for the next one.
        let copy = copied(place);
        let restoring = copy.path().join("storage/restoring");
        let whole = ["complete", "backup.sha256"].map(|name| {
            let path = restoring.join(name);
            let content = fs::read(&path).unwrap();
            (path, content)
        });
        for (what, harm) in HARMS {
            for (path, content) in &whole {
                fs::remove_dir(path).unwrap_or_default();
                fs::write(path, content).unwrap();
            }
            harm(&restoring);
            let damaged = OpenFailure::LeftByRestore(path("restoring/complete"));
            is_said_by_everyone(&copy, &damaged, false, &format!("{when}, {what}"));
        }
        tried += 1;
    });
    assert!(tried > 10, "{tried}");
}

/// One apart that was cut once `complete` was there.
fn cut_apart() -> Place {
    let place = gone_on();
    for calls in 0.. {
        place.disk.put(Fault::Cut(calls));
        assert!(place.restore_apart("apart").is_err());
        place.disk.put(Fault::None);
        if place.has("apart/restoring/complete") {
            break;
        }
    }
    place
}

#[test]
fn sto_4_11_apart_the_mark_of_another_backup_is_damage_and_a_stray_is_told() {
    let place = cut_apart();
    let hash = place.read("apart/restoring/backup.sha256");
    place.write("apart/restoring/backup.sha256", "a\n");
    let coming = place.state("apart/restoring");
    let damaged = OpenFailure::LeftByRestore(path("restoring/complete"));
    let refused = Err(RestoreFailure::Storage(damaged));
    assert_eq!(place.restore_apart("apart"), refused);
    assert!(place.state("apart/restoring") == coming);
    place.write("apart/restoring/backup.sha256", hash);
    let stray = format!("apart/restoring/{STRAY}");
    place.write(&stray, "mine");
    let told = OpenFailure::NotOfRestore(path(&format!("restoring/{STRAY}")));
    let refused = Err(RestoreFailure::Storage(told));
    assert_eq!(place.restore_apart("apart"), refused);
    place.disk.remove(&place.at(&stray)).unwrap();
    assert!(place.restore_apart("apart").is_ok());
    assert!(place.state("apart") == place.state("backup"));
}

/// A restore apart leaves its `complete` only in `restoring`: in the other folder it is only something that is there.
#[test]
fn sto_4_11_apart_a_mark_that_is_in_what_is_kept_is_only_something_that_is_there() {
    let place = gone_on();
    let hash = String::from_utf8(place.read("backup/backup.sha256")).unwrap();
    place.write("apart/replaced/complete", format!("to\n{hash}nope\n"));
    let refused = Err(RestoreFailure::NotEmpty);
    assert_eq!(place.restore_apart("apart"), refused);
    assert!(place.has("apart/replaced/complete"));
}

/// The disk does not say whether they agree, and that is no damage.
#[test]
fn sto_4_11_a_hash_that_the_disk_does_not_give_is_told_as_a_cut_with_its_path() {
    let mut tried = 0;
    cuts(|place, folder, when| {
        if tried > 0 || folder != "restoring" {
            return;
        }
        tried += 1;
        place.disk.put(Fault::Unreadable("backup.sha256"));
        let hash = Some(path("restoring/backup.sha256"));
        let started = open_as(&place.at("storage"), place.disk.clone(), KEY, NEXT_YEAR);
        let cut = OpenFailure::RestoreCut(hash.clone());
        assert_eq!(started.map(drop).err(), Some(cut), "{when}");
        let refused = Err(RestoreFailure::Refused(Moment::Cut, hash));
        assert_eq!(place.undo().map(drop), refused, "{when}");
    });
    assert_eq!(tried, 1);
}
