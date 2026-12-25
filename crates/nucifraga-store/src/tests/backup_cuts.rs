//! A backup that is cut or whose disk fails, after each call (STO-4.1): there is a whole one, or none.

use std::io::ErrorKind;

use super::forgetful::{Fault, Left};
use super::invented::paths_on;
use super::owned::{SAID, written};
use super::state::Place;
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

/// Nothing is taken for damaged, and nothing is left out in silence.
#[test]
fn sto_4_1_a_storage_that_fails_once_while_it_is_read_is_never_a_smaller_backup() {
    let whole_place = before();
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
                    assert!(before.keys().all(|path| copy.contains_key(path)));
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
