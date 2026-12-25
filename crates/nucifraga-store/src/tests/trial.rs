//! What the service asks of the storage besides keeping: to take it before opening it, and whether it can be written now.

use std::fs;
use std::io::ErrorKind;
#[cfg(unix)]
use std::path::Path;

use super::forgetful::{Fault, ForgetfulDisk};
use super::invented::{Chance, RESERVE, Scratch, clock, key, open, open_on, paths, paths_on};
use crate::{CannotWrite, OpenFailure, Outside, Settings, SystemDisk, Taken};
use nucifraga_contracts::Identifier;

fn take(scratch: &Scratch) -> Result<Taken, OpenFailure> {
    let settings = Settings {
        path: scratch.path().to_owned(),
        replica: Identifier::ours("r1").unwrap(),
        key: key(super::invented::KEY),
        reserve: RESERVE,
    };
    let outside = Outside {
        disk: Box::new(SystemDisk),
        clock: Box::new(clock()),
        randomness: Box::new(Chance),
    };
    Taken::take(settings, outside)
}

#[test]
fn sto_1_9_a_storage_that_is_taken_is_of_nobody_else_before_it_is_open() {
    let scratch = Scratch::new();
    let taken = take(&scratch).unwrap();
    assert_eq!(paths(scratch.path()), ["lock"]);
    assert_eq!(take(&scratch).map(drop), Err(OpenFailure::Locked));
    // One that does not open is given back.
    let strange = scratch.path().join("of somebody");
    fs::write(&strange, "").unwrap();
    assert!(taken.open().is_err());
    fs::remove_file(&strange).unwrap();
    let taken = take(&scratch).unwrap();
    assert!(taken.is_new());
    drop(taken.open().unwrap());
    assert!(!take(&scratch).unwrap().is_new());
}

#[test]
fn thr_4_8_a_trial_of_writing_leaves_nothing() {
    let scratch = Scratch::new();
    let directory = open(scratch.path()).unwrap();
    let before = paths(scratch.path());
    assert_eq!(directory.try_writing(), Ok(()));
    assert_eq!(paths(scratch.path()), before);
}

#[test]
fn thr_4_8_a_full_disk_cannot_be_written_and_says_so() {
    let scratch = Scratch::new();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
    let directory = open_on(scratch.path(), disk.clone()).unwrap();
    let before = paths_on(&disk, scratch.path());
    disk.leave_space(0);
    for full in [ErrorKind::StorageFull, ErrorKind::QuotaExceeded] {
        disk.say_when_full(full);
        assert_eq!(directory.try_writing(), Err(CannotWrite::Full));
        assert_eq!(paths_on(&disk, scratch.path()), before);
    }
    disk.leave_space(100);
    assert_eq!(directory.try_writing(), Ok(()));
}

/// To write it, to flush it and to delete it: each one is refused in turn. What is left goes at the next start.
#[test]
fn eng_1_15_a_trial_that_is_cut_at_any_call_says_that_it_cannot_be_written() {
    let scratch = Scratch::new();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
    let directory = open_on(scratch.path(), disk.clone()).unwrap();
    let before = paths_on(&disk, scratch.path());
    for call in 0..3 {
        disk.put(Fault::Once(call, ErrorKind::PermissionDenied));
        assert_eq!(directory.try_writing(), Err(CannotWrite::Refused), "{call}");
    }
    assert_eq!(directory.try_writing(), Ok(()));
    drop(directory);
    assert_ne!(paths_on(&disk, scratch.path()), before);
    drop(open_on(scratch.path(), disk.clone()).unwrap());
    assert_eq!(paths_on(&disk, scratch.path()), before);
}

/// Somebody takes the lock away, or its folder, and another one may be there. It is not ready again, not even if everything
/// comes back.
#[cfg(unix)]
#[test]
fn sto_1_9_whoever_lost_its_lock_cannot_write_again() {
    type Act = fn(&Path);
    let acts: [Act; 4] = [
        |storage| fs::remove_file(storage.join("lock")).unwrap(),
        |storage| {
            fs::remove_file(storage.join("lock")).unwrap();
            fs::write(storage.join("lock"), "").unwrap();
        },
        |storage| fs::rename(storage, storage.with_file_name("elsewhere")).unwrap(),
        |storage| {
            fs::rename(storage, storage.with_file_name("elsewhere")).unwrap();
            fs::create_dir(storage).unwrap();
            fs::write(storage.join("lock"), "").unwrap();
        },
    ];
    for act in acts {
        let scratch = Scratch::new();
        let storage = scratch.path().join("storage");
        let first = open(&storage).unwrap();
        assert_eq!(first.try_writing(), Ok(()));
        act(&storage);
        assert_eq!(first.try_writing(), Err(CannotWrite::LockLost));
        let second = open(&storage).unwrap();
        assert_eq!(second.try_writing(), Ok(()));
        assert_eq!(first.try_writing(), Err(CannotWrite::LockLost));
    }
}

/// So what the other systems have to look at does not happen.
#[cfg(windows)]
#[test]
fn sto_1_9_windows_does_not_let_the_lock_go_nor_its_folder() {
    let scratch = Scratch::new();
    let storage = scratch.path().join("storage");
    let directory = open(&storage).unwrap();
    let lock = storage.join("lock");
    assert!(fs::remove_file(&lock).is_err());
    assert!(fs::rename(&lock, storage.join("other")).is_err());
    assert!(fs::rename(&storage, scratch.path().join("elsewhere")).is_err());
    assert_eq!(directory.try_writing(), Ok(()));
}
