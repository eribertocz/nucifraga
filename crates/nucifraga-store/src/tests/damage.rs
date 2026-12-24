//! Any damage is found, with its path (FMT-3.9, STO-4.12).

use std::fs;

use nucifraga_contracts::Hash;
use nucifraga_ports::{Room, StoreFailure};

use super::forgetful::{Fault, ForgetfulDisk};
use super::invented::{Scratch, append, open, open_on, read, said, stream, written};
use crate::layout;

fn damaged(path: &str) -> StoreFailure {
    StoreFailure::Damaged(layout::path(path))
}

/// The last event too, which no other one follows.
#[test]
fn fmt_3_9_any_byte_of_a_batch_that_changes_is_found() {
    let scratch = Scratch::new();
    written(&open(scratch.path()).unwrap(), "m1", 0, &["a", "b"]);
    let path = "streams/mission/m1/000000000001";
    let place = scratch.path().join(path);
    let whole = fs::read(&place).unwrap();
    for at in 0..whole.len() {
        let mut changed = whole.clone();
        changed[at] ^= 1;
        assert!(
            crate::batch::read(stream("m1").kind, &changed).is_none(),
            "{at}"
        );
        assert!(
            crate::batch::read(stream("m1").kind, &whole[..at]).is_none(),
            "{at}"
        );
    }
    let mut changed = whole.clone();
    changed[100] ^= 1;
    fs::write(&place, changed).unwrap();
    let directory = open(scratch.path()).unwrap();
    assert_eq!(read(&directory, "m1"), Err(damaged(path)));
    // Nobody writes in it, and the others work.
    assert_eq!(append(&directory, "m1", 2, &["c"]), Err(damaged(path)));
    written(&directory, "m2", 0, &["a"]);
}

#[test]
fn fmt_3_9_a_blob_that_changes_is_found_by_its_name() {
    let scratch = Scratch::new();
    let directory = open(scratch.path()).unwrap();
    let name = directory
        .keep(&stream("m1"), Room::Common, b"a blob")
        .unwrap();
    assert_eq!(name, Hash::of_bytes(b"a blob"));
    let path = format!("blobs/mission/m1/{}", name.as_str());
    fs::write(scratch.path().join(&path), b"a glob").unwrap();
    assert_eq!(directory.blob(&stream("m1"), &name), Err(damaged(&path)));
    let again = directory.keep(&stream("m1"), Room::Common, b"a blob");
    assert_eq!(again, Err(damaged(&path)));
}

#[test]
fn sto_1_2_the_same_stored_bytes_written_twice_change_nothing() {
    let scratch = Scratch::new();
    let directory = open(scratch.path()).unwrap();
    let keep = || {
        directory
            .keep(&stream("m1"), Room::Common, b"a blob")
            .unwrap()
    };
    let name = keep();
    let path = scratch
        .path()
        .join(format!("blobs/mission/m1/{}", name.as_str()));
    let written = fs::metadata(&path).unwrap().modified().unwrap();
    assert_eq!(keep(), name);
    assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), written);
    let blob = directory.blob(&stream("m1"), &name).unwrap();
    assert_eq!(blob.as_deref(), Some(&b"a blob"[..]));
}

#[test]
fn sto_4_12_a_hole_names_the_batch_that_should_be_there() {
    let path = |number: i64| format!("streams/mission/m1/{number:012}");
    for missing in [1, 3] {
        let scratch = Scratch::new();
        let directory = open(scratch.path()).unwrap();
        for (after, texts) in [(0, &["a", "b"][..]), (2, &["c"]), (3, &["d"])] {
            written(&directory, "m1", after, texts);
        }
        drop(directory);
        fs::remove_file(scratch.path().join(path(missing))).unwrap();
        let directory = open(scratch.path()).unwrap();
        assert_eq!(read(&directory, "m1"), Err(damaged(&path(missing))));
    }
}

/// What is not read is not taken for the end of a stream nor for a blob that does not exist.
#[test]
fn eng_1_4_what_cannot_be_read_is_never_told_as_less() {
    let scratch = Scratch::new();
    let begun = open(scratch.path()).unwrap();
    written(&begun, "m1", 0, &["a"]);
    written(&begun, "m1", 1, &["b"]);
    let name = begun.keep(&stream("m1"), Room::Common, b"a blob").unwrap();
    drop(begun);
    for looks in 0.. {
        let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
        let directory = open_on(scratch.path(), disk.clone()).unwrap();
        disk.put(Fault::BlindOnce(looks));
        let said = said(&directory, "m1");
        assert!(said == Err(StoreFailure::Unavailable) || said.unwrap() == ["a", "b"]);
        let blob = directory.blob(&stream("m1"), &name);
        assert!(blob == Err(StoreFailure::Unavailable) || blob.unwrap().is_some());
        if !disk.failed() {
            return;
        }
    }
}
