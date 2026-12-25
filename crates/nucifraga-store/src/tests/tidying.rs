//! What was left half done in a stream is ended once the storage is ready, and whoever uses the stream first never sees it
//! (STO-1.4, STO-4.13).

use std::cell::Cell;
use std::fs;
use std::path::Path;
use std::thread;

use nucifraga_ports::{Room, StoreFailure};

use super::forgetful::{Fault, ForgetfulDisk};
use super::invented::{
    Chance, Scratch, Stored, append, clock, open, paths, said, started, stream, tidied, written,
};
use crate::layout::path;
use crate::{Directory, SystemDisk};

fn ready(path: &Path) -> Directory {
    let opened = started(path, SystemDisk, Chance, clock()).unwrap();
    assert_eq!(opened.closed, []);
    opened.directory
}

/// Of `m1`, half a batch and half a blob; `m2` was being deleted; of `m3` only its folders are left; `m4` is whole.
fn left_half_done() -> Scratch {
    let scratch = Scratch::new();
    let directory = open(scratch.path()).unwrap();
    for id in ["m1", "m2", "m4"] {
        written(&directory, id, 0, &["a"]);
        Stored::keep(&directory, &stream(id), Room::Common, b"a").unwrap();
    }
    drop(directory);
    let at = |inside: &str| scratch.path().join(inside);
    fs::write(at("streams/mission/m1/.tmp-00"), "half").unwrap();
    fs::write(at("blobs/mission/m1/.tmp-00"), "half").unwrap();
    fs::write(at("streams/mission/m2/gone"), "").unwrap();
    fs::create_dir(at("streams/mission/m3")).unwrap();
    fs::create_dir(at("blobs/mission/m3")).unwrap();
    scratch
}

fn is_there(scratch: &Scratch, inside: &str) -> bool {
    scratch.path().join(inside).exists()
}

#[test]
fn sto_4_13_what_was_left_half_done_in_a_stream_is_ended_after_the_start() {
    let scratch = left_half_done();
    let before = paths(scratch.path());
    let directory = ready(scratch.path());
    assert_eq!(paths(scratch.path()), before, "the start does not touch it");
    assert_eq!(tidied(&directory), []);
    let left = paths(scratch.path());
    let is_half_done = |path: &String| path.contains(".tmp-") || path.contains("/m2");
    let whole: Vec<String> = before
        .into_iter()
        .filter(|path| !is_half_done(path))
        .collect();
    assert_eq!(left, whole);
    for folder in [
        "streams/mission/m2",
        "streams/mission/m3",
        "blobs/mission/m3",
    ] {
        assert!(!is_there(&scratch, folder), "{folder}");
    }
    for (id, says) in [("m1", &["a"][..]), ("m2", &[]), ("m3", &[]), ("m4", &["a"])] {
        assert_eq!(said(&directory, id).unwrap(), says, "{id}");
    }
}

/// Before anybody has ended it, and what is written then stays.
#[test]
fn sto_4_13_whoever_uses_a_stream_first_never_sees_what_was_half_done() {
    let scratch = left_half_done();
    let directory = ready(scratch.path());
    for (id, says) in [("m1", &["a"][..]), ("m2", &[]), ("m3", &[])] {
        assert_eq!(said(&directory, id).unwrap(), says, "{id}");
        let last = i64::try_from(says.len()).unwrap();
        written(&directory, id, last, &["b"]);
        Stored::keep(&directory, &stream(id), Room::Common, b"b").unwrap();
    }
    let blobs = |id: &str| paths(&scratch.path().join("blobs/mission").join(id)).len();
    assert_eq!(blobs("m2"), 1, "those of before went with it");
    assert_eq!(tidied(&directory), []);
    assert_eq!(said(&directory, "m1").unwrap(), ["a", "b"]);
    assert_eq!(said(&directory, "m2").unwrap(), ["b"]);
    assert_eq!(said(&directory, "m3").unwrap(), ["b"]);
    assert_eq!([blobs("m1"), blobs("m2"), blobs("m3")], [2, 1, 1]);
}

#[test]
fn sto_4_13_what_cannot_be_ended_is_told_once_and_closes_only_its_stream() {
    let scratch = left_half_done();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
    let opened = started(scratch.path(), disk.clone(), Chance, clock()).unwrap();
    disk.put(Fault::Denied("m1"));
    let directory = opened.directory;
    let refused = |inside| StoreFailure::Refused(path(inside));
    let told = tidied(&directory);
    assert_eq!(
        told,
        [refused("blobs/mission/m1"), refused("streams/mission/m1")]
    );
    assert!(said(&directory, "m1").is_err());
    assert_eq!(said(&directory, "m2").unwrap(), [""; 0]);
    assert_eq!(said(&directory, "m4").unwrap(), ["a"]);
    disk.put(Fault::None);
    assert_eq!(said(&directory, "m1").unwrap(), ["a"]);
    assert_eq!(tidied(&directory), []);
}

#[test]
fn sto_4_13_it_ends_when_the_service_does() {
    let scratch = left_half_done();
    let directory = ready(scratch.path());
    let before = paths(scratch.path());
    directory.end_half_done(&|| true, &mut |told| panic!("{told:?}"));
    assert_eq!(paths(scratch.path()), before);
    // After some of them.
    let asked = Cell::new(0);
    let is_ending = || {
        asked.set(asked.get() + 1);
        asked.get() > 1
    };
    directory.end_half_done(&is_ending, &mut |told| panic!("{told:?}"));
    assert_eq!(asked.get(), 2);
    assert!(is_there(&scratch, "streams/mission/m1/.tmp-00"));
}

/// It would be a line of the log for each stream.
#[test]
fn sto_4_13_a_disk_that_refuses_everything_is_told_once() {
    let scratch = left_half_done();
    for calls in 0..3 {
        let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
        let opened = started(scratch.path(), disk.clone(), Chance, clock()).unwrap();
        disk.put(Fault::Cut(calls));
        assert_eq!(tidied(&opened.directory), [StoreFailure::Unavailable]);
    }
}

#[test]
fn sto_4_13_who_writes_meanwhile_loses_nothing() {
    let scratch = Scratch::new();
    let directory = open(scratch.path()).unwrap();
    let ids: Vec<String> = (0..20).map(|id| format!("m{id}")).collect();
    thread::scope(|scope| {
        let writing = scope.spawn(|| {
            for after in 0..5 {
                for id in &ids {
                    append(&directory, id, after, &["a"]).unwrap();
                    Stored::keep(&directory, &stream(id), Room::Common, b"a").unwrap();
                }
            }
        });
        while !writing.is_finished() {
            assert_eq!(tidied(&directory), []);
        }
    });
    for id in &ids {
        assert_eq!(said(&directory, id).unwrap(), ["a"; 5]);
    }
}
