//! One replica in a directory (STO-1.9).

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Barrier};

use super::invented::{Chance, Scratch, open};
use crate::files::Files;
use crate::layout::LOCK;
use crate::lock::Lock;
use crate::{OpenFailure, SystemDisk};

/// With it, this test is the other process: it opens this directory and waits to be killed.
const HELD: &str = "NUCIFRAGA_TEST_HOLDS";
const OPENED: &str = "it is open";

#[test]
fn sto_1_9_something_else_in_the_place_of_the_lock_is_damage() {
    let scratch = Scratch::new();
    std::fs::create_dir(scratch.path().join("lock")).unwrap();
    let refused = open(scratch.path()).map(drop);
    assert_eq!(
        refused,
        Err(OpenFailure::Damaged(crate::layout::path("lock")))
    );
}

#[test]
fn sto_1_9_a_second_process_is_refused_until_the_first_one_is_killed() {
    if let Some(held) = std::env::var_os(HELD) {
        let _directory = open(Path::new(&held)).unwrap();
        println!("{OPENED}");
        std::thread::sleep(std::time::Duration::from_secs(60));
        return;
    }
    let scratch = Scratch::new();
    let name = "tests::lock::sto_1_9_a_second_process_is_refused_until_the_first_one_is_killed";
    let mut other = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env(HELD, scratch.path())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let said = BufReader::new(other.stdout.take().unwrap()).lines();
    let opened = said.map_while(Result::ok).any(|line| line.contains(OPENED));
    let refused = open(scratch.path()).map(drop);
    other.kill().unwrap();
    other.wait().unwrap();
    assert!(opened);
    assert_eq!(refused, Err(OpenFailure::Locked));
    // The file stays, and says nothing: what counts is the lock of the system.
    assert!(scratch.path().join("lock").exists());
    assert_eq!(open(scratch.path()).map(drop), Ok(()));
}

/// A process that is being started has for an instant the files of the one that starts it.
#[test]
fn sto_1_9_the_lock_ends_although_another_process_has_its_file() {
    let scratch = Scratch::new();
    let files = |scratch: &Scratch| Files {
        storage: scratch.path().to_owned(),
        sign: LOCK,
        disk: Arc::new(SystemDisk),
        randomness: Arc::new(Chance),
    };
    let lock = Lock::take(&files(&scratch), LOCK).unwrap();
    let copy = lock.file.try_clone().unwrap();
    drop(lock);
    assert!(Lock::take(&files(&scratch), LOCK).is_ok());
    drop(copy);
}

#[test]
fn sto_1_9_of_several_that_begin_at_once_one_wins_and_the_others_are_locked() {
    for _ in 0..50 {
        let scratch = Scratch::new();
        let storage = scratch.path().join("storage");
        let all = Barrier::new(6);
        let opened = std::thread::scope(|threads| {
            let start = || {
                all.wait();
                open(&storage)
            };
            let starts = [(); 6].map(|()| threads.spawn(start));
            starts.map(|start| start.join().unwrap())
        });
        let refused = opened.iter().filter_map(|opened| opened.as_ref().err());
        let refused: Vec<_> = refused.collect();
        assert_eq!(refused, [&OpenFailure::Locked; 5]);
    }
}
