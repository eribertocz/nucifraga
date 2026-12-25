//! A backup that is cut or whose disk fails, after each call (STO-4.1): there is a whole one, or none.

use std::io::ErrorKind;
use std::sync::{Arc, Mutex};

use super::forgetful::{Fault, Left};
use super::invented::paths_on;
use super::owned::{SAID, written};
use super::restore_model::State;
use super::state::{Place, texts};
use super::while_used::Meanwhile;
use crate::{BackupFailure, Damage, Disk};
use nucifraga_ports::Owner;

/// Small, because it is copied once for each call.
fn before() -> Place {
    let place = Place::empty();
    let store = place.open_at(super::owned::TODAY);
    written(&store, "c1", 0, &Owner::Company, SAID);
    drop(store);
    place
}

#[test]
fn sto_4_1_after_a_cut_in_any_call_there_is_a_whole_backup_or_no_index() {
    let mut whole = 0;
    let whole_place = before();
    for destination in ["backup", "apart"] {
        for calls in 0.. {
            let place = whole_place.again();
            let before = place.state("storage");
            place.disk.put(Fault::Cut(calls));
            let made = place.back_up_on(
                place.disk.clone(),
                super::invented::KEY,
                destination,
                Damage::Stops,
            );
            for left in Left::ALL {
                let found = place.with(place.disk.after_a_cut(left));
                let at = place.at(destination);
                let has_index = found.disk.look(&at.join("backup.json")).is_ok();
                let when = format!("{calls} calls, {left:?}");
                assert!(has_index || made.is_err(), "{when}");
                if has_index {
                    let verified = crate::verify(&at, Box::new(found.disk.clone()));
                    assert!(verified.is_ok(), "{when}: {verified:?}");
                    whole += 1;
                }
                let storage = super::state::state_on(&found.disk, &place.at("storage"));
                assert!(storage == before, "{when}");
            }
            if made.is_ok() {
                break;
            }
        }
    }
    assert!(whole > 10);
}

/// And whoever tries again finds the place free.
#[test]
fn sto_4_1_a_backup_that_fails_in_any_call_leaves_nothing_of_it() {
    let whole_place = before();
    for (reason, expected) in [
        (ErrorKind::Other, BackupFailure::Destination),
        (ErrorKind::StorageFull, BackupFailure::Full),
    ] {
        for calls in 0.. {
            let place = whole_place.again();
            place.write("destination/lost+found/a", "");
            place.disk.put(Fault::Once(calls, reason));
            let back_up = || {
                place.back_up_on(
                    place.disk.clone(),
                    super::invented::KEY,
                    "destination",
                    Damage::Stops,
                )
            };
            let made = back_up();
            let has_failed = place.disk.failed();
            if !has_failed {
                assert!(made.is_ok() && calls > 20);
                break;
            }
            assert_eq!(made, Err(expected.clone()), "{calls} calls");
            let left = paths_on(&place.disk, &place.at("destination"));
            assert_eq!(left, ["lost+found/a"], "{calls} calls");
            assert!(back_up().is_ok());
        }
    }
}

/// Each file is in the copy or, if nobody could say what its folder held, that is told: there is an empty file in the place of
/// the folder, or in that of the first batch that nobody saw.
fn nothing_is_left_out(before: &State, copy: &State) {
    for path in before.keys().filter(|path| !copy.contains_key(*path)) {
        let (folder, _) = path.rsplit_once('/').unwrap();
        let told = copy.iter().any(|(one, content)| {
            let is_before = one.starts_with(folder) && one < path;
            is_before && content.is_empty()
        });
        assert!(told, "{path}");
    }
}

/// Nothing is taken for damaged, and nothing is left out in silence.
#[test]
fn sto_4_1_a_storage_that_fails_once_while_it_is_read_is_never_a_smaller_backup() {
    let whole_place = Place::new();
    for damage in [Damage::Stops, Damage::Stays] {
        for looks in 0.. {
            let place = whole_place.again();
            let before = place.state("storage");
            place.disk.put(Fault::BlindOnce(looks));
            let made = place.back_up(damage);
            let has_failed = place.disk.failed();
            place.disk.put(Fault::None);
            match made {
                Ok(made) => {
                    let copy = place.state("backup");
                    nothing_is_left_out(&before, &copy);
                    // One that says that nobody knows what came next is one more.
                    let different = copy
                        .iter()
                        .filter(|(path, content)| before.get(*path) != Some(*content));
                    assert_eq!(different.count(), made.damaged, "{looks} looks");
                    assert!(damage == Damage::Stays || made.damaged == 0);
                    drop(place.verify("backup").unwrap());
                }
                Err(_) => assert!(!place.has("backup"), "{looks} looks"),
            }
            if !has_failed {
                assert!(looks > 20);
                break;
            }
        }
    }
}

/// The same of a storage where much was already damaged, which has to be copied as it is.
#[test]
fn sto_4_12_a_storage_with_damage_that_fails_once_is_copied_as_it_is_or_not_at_all() {
    let whole_place = Place::new();
    for name in ["c1/000000000002", "words/000000000001"] {
        whole_place.harm(&format!("storage/streams/conversation/{name}"));
    }
    for name in [
        super::state::OLD_COMPANY,
        "streams/conversation/clear/000000000002",
    ] {
        whole_place
            .disk
            .remove(&whole_place.at(&format!("storage/{name}")))
            .unwrap();
    }
    let before = whole_place.state("storage");
    for looks in 0.. {
        let place = whole_place.again();
        place.disk.put(Fault::BlindOnce(looks));
        let made = place.back_up(Damage::Stays);
        let has_failed = place.disk.failed();
        place.disk.put(Fault::None);
        if made.is_ok() {
            let copy = place.state("backup");
            nothing_is_left_out(&before, &copy);
            drop(place.verify("backup").unwrap());
        } else {
            assert!(!place.has("backup"), "{looks} looks");
        }
        if !has_failed {
            assert_eq!(made.map(|made| made.damaged), Ok(4));
            break;
        }
    }
}

/// Writing fails in any call, also when what was copied has to be taken out again.
#[test]
fn sto_4_12_a_backup_with_damage_that_cannot_be_written_leaves_nothing_of_it() {
    let whole_place = before();
    whole_place.harm("storage/streams/conversation/c1/000000000001");
    whole_place.write("storage/streams/conversation/old/000000000001", "half");
    whole_place.write("storage/streams/conversation/old/gone", "");
    let blob = nucifraga_contracts::Hash::of_bytes(b"old");
    let there = format!("storage/blobs/conversation/old/{}", blob.as_str());
    whole_place.write(&there, "old");
    for calls in 0.. {
        let place = whole_place.again();
        place.disk.put(Fault::Once(calls, ErrorKind::Other));
        let made = place.back_up(Damage::Stays);
        if !place.disk.failed() {
            assert_eq!(made.map(|made| made.damaged), Ok(1));
            let left_out = place.index("backup").left_out;
            assert_eq!(left_out.items().len(), 1);
            assert_eq!(left_out.items()[0].as_str(), "streams/conversation/old");
            break;
        }
        assert_eq!(made, Err(BackupFailure::Destination), "{calls} calls");
        assert!(!place.has("backup"), "{calls} calls");
    }
}

/// From some moment the disk lets nothing be written nor deleted.
#[test]
fn sto_4_1_what_a_backup_that_failed_could_not_delete_is_told() {
    let whole_place = before();
    let mut left = 0;
    for calls in 0.. {
        let place = whole_place.again();
        let faulty = place.disk.clone();
        let act = Box::new(move || faulty.put(Fault::ReadOnly));
        let disk = Meanwhile::new(place.disk.clone(), calls, act);
        let made = place.back_up_on(disk.clone(), super::invented::KEY, "backup", Damage::Stops);
        if !disk.has_acted() {
            assert!(made.is_ok());
            break;
        }
        let is_told = matches!(&made, Err(BackupFailure::Left { .. }));
        left += usize::from(is_told);
        // Only the files that it wrote are named, and each one is there.
        if made.is_err() {
            let mut files = match made {
                Err(BackupFailure::Left { files, .. }) => files,
                _ => Vec::new(),
            };
            files.sort();
            let mut there = Vec::new();
            if place.has("backup") {
                there = paths_on(&place.disk, &place.at("backup"));
                there.retain(|path| !path.contains(".tmp-"));
            }
            assert_eq!(texts(&files), there, "{calls} calls");
        }
    }
    assert!(left > 20, "{left}");
}

/// Two may see the same folder empty. What one that ended well wrote there is never touched by the one that did not.
#[test]
fn sto_4_1_a_backup_that_fails_deletes_nothing_of_another_one() {
    let whole_place = before();
    let mut failed = 0;
    for is_there in [false, true] {
        for calls in 0.. {
            let place = whole_place.again();
            if is_there {
                place.write("backup/lost+found/a", "");
            }
            let ended = Arc::new(Mutex::new(false));
            let (other, other_ended) = (place.again_on_the_same_disk(), Arc::clone(&ended));
            let act = Box::new(move || {
                *other_ended.lock().unwrap() = other.back_up(Damage::Stops).is_ok();
            });
            let disk = Meanwhile::new(place.disk.clone(), calls, act);
            let made =
                place.back_up_on(disk.clone(), super::invented::KEY, "backup", Damage::Stops);
            let has_ended = *ended.lock().unwrap();
            let when = format!("{is_there}, {calls} calls: {made:?}");
            assert!(made.is_ok() || disk.has_acted(), "{when}");
            assert!(!matches!(made, Err(BackupFailure::Left { .. })), "{when}");
            if made.is_ok() || has_ended {
                assert!(place.verify("backup").is_ok(), "{when}");
            }
            failed += usize::from(made.is_err() && has_ended);
            if !disk.has_acted() {
                break;
            }
        }
    }
    assert!(failed > 5, "{failed}");
}

/// Nor a file that somebody else puts there with one of its names.
#[test]
fn sto_4_12_a_backup_that_fails_does_not_delete_a_file_of_somebody_else() {
    let whole_place = before();
    let mut failed = 0;
    for calls in 0.. {
        let place = whole_place.again();
        let (disk, there) = (place.disk.clone(), place.at("backup/format"));
        let act = Box::new(move || {
            if disk.look(there.parent().unwrap()).is_ok() && disk.look(&there).is_err() {
                disk.write(&there, "mine");
            }
        });
        let disk = Meanwhile::new(place.disk.clone(), calls, act);
        let made = place.back_up_on(disk.clone(), super::invented::KEY, "backup", Damage::Stops);
        if made.is_err() {
            failed += 1;
            assert_eq!(place.read("backup/format"), b"mine", "{calls} calls");
        }
        if !disk.has_acted() {
            break;
        }
    }
    assert!(failed > 20, "{failed}");
}
