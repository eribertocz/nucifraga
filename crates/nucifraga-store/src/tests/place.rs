//! Each file is whole or is not there, whenever the power is cut (STO-1.4).

use std::fs;
use std::io;
use std::path::Path;

use nucifraga_ports::doubles::CountedRandomness;
use nucifraga_ports::{NoRandomness, Randomness};

use super::forgetful::{ForgetfulDisk, Left};
use super::scratch::Scratch;
use crate::{Disk, Placed, SystemDisk, place, settle};

const FOLDERS: [&str; 2] = ["streams/mission/m1", "streams/mission/m2"];
const NAMES: [&str; 2] = ["one", "two"];
const CONTENT: &[u8] = b"all of it";
/// More calls than any of these tests makes.
const NO_CUT: usize = 1000;

/// Writes every file, and gives those that were confirmed before the disk failed.
fn write(disk: &dyn Disk, randomness: &dyn Randomness, storage: &Path) -> Vec<String> {
    let mut confirmed = Vec::new();
    for inside in FOLDERS {
        let settled = settle(disk, storage, inside);
        for name in NAMES {
            let place = || place(disk, randomness, (&storage.join(inside), name), CONTENT);
            if settled.is_ok() && place().is_ok() {
                confirmed.push(format!("{inside}/{name}"));
            }
        }
    }
    confirmed
}

/// Looks at what each cut may leave: what was confirmed is there, and what is there is whole.
fn look(disk: &ForgetfulDisk, storage: &Path, confirmed: &[String]) {
    for left in Left::ALL {
        let found = disk.after_the_cut(storage, left);
        for inside in FOLDERS {
            for name in NAMES {
                let path = format!("{inside}/{name}");
                match fs::read(found.path().join(&path)) {
                    Ok(content) => assert_eq!(content, CONTENT, "{path}, left {left:?}"),
                    Err(_) => assert!(!confirmed.contains(&path), "{path}, left {left:?}"),
                }
            }
        }
    }
}

#[test]
fn sto_1_4_what_was_confirmed_is_there_after_a_cut_in_any_call() {
    for calls in 0.. {
        let scratch = Scratch::new();
        let disk = ForgetfulDisk::new(calls);
        let confirmed = write(&disk, &CountedRandomness::default(), scratch.path());
        look(&disk, scratch.path(), &confirmed);
        if !disk.is_cut() {
            assert_eq!(confirmed.len(), FOLDERS.len() * NAMES.len());
            return;
        }
    }
}

/// The names that a killed process left are seen by the next one, and are not on disk until somebody flushes them.
#[test]
fn sto_1_4_what_a_killed_process_left_is_confirmed_only_on_disk() {
    for calls in 0.. {
        let scratch = Scratch::new();
        let disk = ForgetfulDisk::new(calls);
        let randomness = CountedRandomness::default();
        write(&disk, &randomness, scratch.path());
        let was_killed = disk.is_cut();
        disk.begin_again(NO_CUT);
        let confirmed = write(&disk, &randomness, scratch.path());
        assert_eq!(confirmed.len(), FOLDERS.len() * NAMES.len());
        look(&disk, scratch.path(), &confirmed);
        if !was_killed {
            return;
        }
    }
}

#[test]
fn sto_1_4_a_name_that_is_taken_is_not_written_again() {
    let scratch = Scratch::new();
    let randomness = CountedRandomness::default();
    let place = |content: &[u8]| {
        let there = (scratch.path(), "one");
        place(&SystemDisk, &randomness, there, content).unwrap()
    };
    assert_eq!(place(b"first"), Placed::New);
    assert_eq!(place(b"second"), Placed::Taken);
    assert_eq!(fs::read(scratch.path().join("one")).unwrap(), b"first");
    assert_eq!(fs::read_dir(scratch.path()).unwrap().count(), 1);
}

struct NoChance;

impl Randomness for NoChance {
    fn fill(&self, _: &mut [u8]) -> Result<(), NoRandomness> {
        Err(NoRandomness)
    }
}

#[test]
fn eng_1_4_without_random_bytes_nothing_is_written() {
    let scratch = Scratch::new();
    let placed = place(&SystemDisk, &NoChance, (scratch.path(), "one"), CONTENT);
    assert_eq!(
        placed.map_err(|error| error.kind()),
        Err(io::ErrorKind::Other)
    );
    assert_eq!(fs::read_dir(scratch.path()).unwrap().count(), 0);
}

#[cfg(unix)]
#[test]
fn sto_1_4_on_linux_and_macos_only_the_owner_reads_what_is_kept() {
    use std::os::unix::fs::PermissionsExt;
    let scratch = Scratch::new();
    write(&SystemDisk, &CountedRandomness::default(), scratch.path());
    let mode = |path: &str| {
        let kept = fs::metadata(scratch.path().join(path)).unwrap();
        kept.permissions().mode() & 0o777
    };
    for folder in ["streams", "streams/mission", FOLDERS[0]] {
        assert_eq!(mode(folder), 0o700);
    }
    assert_eq!(mode("streams/mission/m1/one"), 0o600);
}
