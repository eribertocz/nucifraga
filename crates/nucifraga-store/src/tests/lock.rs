//! One replica in a directory (STO-1.9).

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};

use super::invented::{Scratch, open};
use crate::OpenFailure;

/// With it, this test is the other process: it opens this directory and waits to be killed.
const HELD: &str = "NUCIFRAGA_TEST_HOLDS";
const OPENED: &str = "it is open";

#[test]
fn sto_1_9_a_lock_that_cannot_be_opened_is_not_one_that_is_held() {
    let scratch = Scratch::new();
    std::fs::create_dir(scratch.path().join("lock")).unwrap();
    let refused = open(scratch.path()).map(drop);
    assert_eq!(refused, Err(OpenFailure::Unavailable));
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
