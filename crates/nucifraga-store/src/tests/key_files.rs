//! The files that an administrator keeps (FMT-5.5).

use std::fs;
use std::io::ErrorKind;
use std::sync::atomic::AtomicU64;

use super::forgetful::{Fault, ForgetfulDisk, Left};
use super::invented::{Chance, ChanceFor, Scratch, paths};
use crate::{InstallationKey, SystemDisk, SystemRandomness, new_key_files};

const BOTH: [&str; 2] = ["audit.key", "storage.key"];

#[test]
fn fmt_5_5_keys_new_makes_two_different_keys_that_only_their_owner_reads() {
    let scratch = Scratch::new();
    let folder = scratch.path().join("keys");
    // One with other things, and one that does not exist.
    fs::write(
        scratch.path().join("nucifraga.toml"),
        "of the administrator",
    )
    .unwrap();
    for folder in [scratch.path(), &folder] {
        new_key_files(folder, &SystemDisk, &SystemRandomness).unwrap();
        let read = BOTH.map(|name| fs::read(folder.join(name)).unwrap());
        assert_ne!(read[0], read[1]);
        for content in read {
            assert_eq!((content.len(), content[64]), (65, b'\n'));
            assert!(InstallationKey::of_file(&content).is_some());
        }
        #[cfg(unix)]
        for name in BOTH {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(folder.join(name))
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o600);
        }
    }
}

#[test]
fn fmt_5_5_keys_new_never_writes_over_a_key() {
    for name in BOTH {
        let scratch = Scratch::new();
        fs::write(
            scratch.path().join("nucifraga.toml"),
            "of the administrator",
        )
        .unwrap();
        fs::write(scratch.path().join(name), "of before").unwrap();
        let refused = new_key_files(scratch.path(), &SystemDisk, &Chance).unwrap_err();
        assert_eq!(refused.kind(), ErrorKind::AlreadyExists);
        let mut expected = vec!["nucifraga.toml", name];
        expected.sort_unstable();
        assert_eq!(paths(scratch.path()), expected);
        assert_eq!(fs::read(scratch.path().join(name)).unwrap(), b"of before");
    }
}

/// Whoever is told that they were made may delete the old ones: they are on disk, with their folder.
#[test]
fn fmt_5_5_the_keys_are_on_disk_when_they_are_told_and_none_stays_after_a_failure() {
    for calls in 0.. {
        let scratch = Scratch::new();
        let folder = scratch.path().join("keys");
        let fault = Fault::Once(calls, ErrorKind::Other);
        let disk = ForgetfulDisk::over(scratch.path(), fault);
        let made = new_key_files(&folder, &disk, &Chance);
        if made.is_err() {
            assert!(paths(scratch.path()).is_empty(), "{calls} calls");
            continue;
        }
        assert!(!disk.failed(), "no failure is hidden");
        for left in Left::ALL {
            let found = disk.after_a_cut(scratch.path(), left);
            for name in BOTH {
                let content = fs::read(found.path().join("keys").join(name)).unwrap();
                assert!(InstallationKey::of_file(&content).is_some());
            }
        }
        return;
    }
}

/// The one that they made stays, and the other one, which is of nobody, goes.
#[test]
fn fmt_5_5_a_key_that_somebody_makes_at_the_same_time_is_not_taken_away() {
    let scratch = Scratch::new();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::KeyAtFolder);
    let refused = new_key_files(scratch.path(), &disk, &Chance).unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::AlreadyExists);
    assert_eq!(paths(scratch.path()), ["audit.key"]);
    let kept = fs::read(scratch.path().join("audit.key")).unwrap();
    assert_eq!(kept, b"of somebody");
}

/// Cut between the two, or in one of them, whoever repeats it loses nothing: it is refused, and gives another folder.
#[test]
fn eng_1_15_keys_new_that_was_cut_is_never_written_over() {
    for calls in 0.. {
        let scratch = Scratch::new();
        let disk = ForgetfulDisk::over(scratch.path(), Fault::Cut(calls));
        let made = new_key_files(scratch.path(), &disk, &Chance).is_ok();
        let found = disk.after_a_cut(scratch.path(), Left::Everything);
        let left = paths(found.path());
        let again = new_key_files(found.path(), &SystemDisk, &SystemRandomness);
        assert_eq!(again.is_err(), !left.is_empty(), "{calls} calls");
        if made {
            assert_eq!(left, BOTH);
            return;
        }
    }
}

#[test]
fn eng_1_4_without_random_bytes_no_file_of_a_key_is_made() {
    for times in 0..2 {
        let scratch = Scratch::new();
        let randomness = ChanceFor(AtomicU64::new(times));
        assert!(new_key_files(scratch.path(), &SystemDisk, &randomness).is_err());
        assert!(paths(scratch.path()).is_empty());
    }
}
