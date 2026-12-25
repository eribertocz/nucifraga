//! A failure that passes, in each call to the disk: it is never told as damage, and the next operation works, in the same
//! process and without a new start (STO-4.13).

use nucifraga_contracts::Hash;
use nucifraga_ports::{Room, StoreFailure};

use super::forgetful::{Fault, ForgetfulDisk};
use super::invented::{
    Chance, Scratch, Stored, append, clock, open_on, opened, said, stream, written,
};
use crate::Directory;

const BLOB: &[u8] = b"a blob";
const EVENTS: [&str; 3] = ["a", "b", "c"];

/// It is asked of a stream with events and a blob, and says whether it did what it had to.
type Operation = fn(&Directory) -> Result<bool, StoreFailure>;

const OPERATIONS: [(&str, Operation); 5] = [
    ("read", |directory| Ok(said(directory, "m1")? == EVENTS)),
    ("blob", |directory| {
        let blob = directory.blob(&stream("m1"), &Hash::of_bytes(BLOB))?;
        Ok(blob.as_deref() == Some(BLOB))
    }),
    // If the one that failed is there, this one is told that the stream ends elsewhere, and both are right.
    ("append", |directory| {
        append(directory, "m1", 3, &["d"])?;
        Ok(said(directory, "m1")? == ["a", "b", "c", "d"])
    }),
    ("keep", |directory| {
        let kept = directory.keep(&stream("m1"), Room::Common, b"another")?;
        Ok(directory.blob(&stream("m1"), &kept)?.is_some())
    }),
    ("delete", |directory| {
        directory.delete(&stream("m1"))?;
        Ok(said(directory, "m1")?.is_empty())
    }),
];

fn storage() -> (Scratch, ForgetfulDisk) {
    let scratch = Scratch::new();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
    let directory = open_on(scratch.path(), disk.clone()).unwrap();
    written(&directory, "m1", 0, &EVENTS[..1]);
    written(&directory, "m1", 1, &EVENTS[1..]);
    directory.keep(&stream("m1"), Room::Common, BLOB).unwrap();
    drop(directory);
    (scratch, disk)
}

fn is_damage(failure: &StoreFailure) -> bool {
    matches!(failure, StoreFailure::Damaged(_))
}

#[test]
fn sto_4_13_after_one_failure_in_any_call_the_next_operation_works() {
    for (name, operation) in OPERATIONS {
        for calls in 0.. {
            let (scratch, disk) = storage();
            let directory = open_on(scratch.path(), disk.clone()).unwrap();
            disk.put(Fault::AnyOnce(calls));
            let when = format!("{name}, {calls} calls");
            match operation(&directory) {
                Ok(is_done) => assert!(is_done, "{when}"),
                Err(failure) => assert!(!is_damage(&failure), "{when}"),
            }
            let has_failed = disk.failed();
            disk.put(Fault::None);
            assert_eq!(operation(&directory), Ok(true), "{when}, again");
            if !has_failed {
                assert!(calls > 20, "{name}, {calls} calls");
                break;
            }
        }
    }
}

/// Also with something half done, that the start has to end.
#[test]
fn sto_4_13_after_one_failure_in_any_call_of_the_start_everything_works() {
    for calls in 0.. {
        let (scratch, disk) = storage();
        let folder = scratch.path().join("streams/mission/m1");
        disk.write(&folder.join(".tmp-1"), "");
        disk.put(Fault::AnyOnce(calls));
        let opened = opened(scratch.path(), disk.clone(), Chance, clock());
        let has_failed = disk.failed();
        disk.put(Fault::None);
        let directory = match opened {
            Ok(opened) => opened.directory,
            // The first level was refused.
            Err(_) => open_on(scratch.path(), disk).unwrap(),
        };
        for (name, operation) in OPERATIONS {
            let answer = operation(&directory);
            // What the ones before wrote is there too.
            let is_right = answer.is_ok_and(|is_done| is_done || name == "read");
            assert!(is_right, "{name}, {calls} calls");
        }
        if !has_failed {
            assert!(calls > 100, "{calls} calls");
            return;
        }
    }
}
