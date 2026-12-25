//! What a call that failed may have left is not believed until it is flushed (STO-1.4): after a failure, or after a process
//! that was killed, each operation is tried alone, the power is cut, and what it told has to be true.

use std::io::ErrorKind;
use std::path::Path;

use nucifraga_contracts::Hash;
use nucifraga_ports::{Appended, Room, StoreFailure};

use super::forgetful::{Fault, ForgetfulDisk, Left};
use super::invented::{Scratch, Stored, append, open_on, paths_on, said, stream};
use crate::{Directory, Disk};

const BLOB: &[u8] = b"a blob";

/// What is asked for after the failure. Nothing goes before it, because it could flush what it needs.
#[derive(Clone, Copy, Debug)]
enum Asked {
    Read,
    Blob,
    Append,
    Keep,
    Delete,
}

const ASKED: [Asked; 5] = [
    Asked::Read,
    Asked::Blob,
    Asked::Append,
    Asked::Keep,
    Asked::Delete,
];

/// What it told.
#[derive(Debug)]
enum Told {
    Says(Vec<String>),
    Blob(Option<Vec<u8>>),
    EndsWith(&'static str),
    Deleted,
    /// A failure promises nothing.
    Nothing,
}

/// A stream that is born, is deleted and is born again.
fn write(directory: &Directory) -> Result<(), StoreFailure> {
    let keep = || directory.keep(&stream("m1"), Room::Common, BLOB);
    append(directory, "m1", 0, &["a"])?;
    // Another one before, so that its folder is already known.
    directory.keep(&stream("m1"), Room::Common, b"another blob")?;
    keep()?;
    append(directory, "m1", 1, &["b", "c"])?;
    directory.delete(&stream("m1"))?;
    keep()?;
    append(directory, "m1", 0, &["d"]).map(drop)
}

fn ask(directory: &Directory, asked: Asked) -> Told {
    let name = Hash::of_bytes(BLOB);
    let told = match asked {
        Asked::Read => said(directory, "m1").map(Told::Says),
        Asked::Blob => directory.blob(&stream("m1"), &name).map(Told::Blob),
        Asked::Append => return write_at_the_end(directory),
        Asked::Keep => {
            let kept = directory.keep(&stream("m1"), Room::Common, BLOB);
            kept.map(|_| Told::Blob(Some(BLOB.to_vec())))
        }
        Asked::Delete => directory.delete(&stream("m1")).map(|()| Told::Deleted),
    };
    told.unwrap_or(Told::Nothing)
}

/// Whoever does not know where the stream ends tries.
fn write_at_the_end(directory: &Directory) -> Told {
    for after in [0, 1, 3] {
        match append(directory, "m1", after, &["new"]) {
            Ok(Appended::EndsElsewhere) => {}
            Ok(_) => return Told::EndsWith("new"),
            Err(_) => return Told::Nothing,
        }
    }
    panic!("the stream ends nowhere")
}

fn look(storage: &Path, disk: &ForgetfulDisk, told: &Told, when: &str) {
    // What was deleted has gone already, and not because the start ends it.
    let has_files = paths_on(disk, storage)
        .iter()
        .any(|path| path.contains("m1"));
    let directory = open_on(storage, disk.clone()).unwrap();
    let found = said(&directory, "m1").unwrap();
    let blob = directory
        .blob(&stream("m1"), &Hash::of_bytes(BLOB))
        .unwrap();
    let is_true = match told {
        Told::Says(texts) => found == *texts,
        Told::Blob(told) => blob == *told,
        Told::EndsWith(text) => found.last().is_some_and(|last| last == text),
        Told::Deleted => !has_files,
        Told::Nothing => true,
    };
    assert!(
        is_true,
        "{when}: {told:?}, and there is {found:?} and {blob:?}"
    );
}

/// Fails after so many calls, asks for one thing and cuts the power. It gives whether there were so many.
fn try_one(calls: usize, asked: Asked, is_killed: bool) -> bool {
    let scratch = Scratch::new();
    let storage = scratch.path();
    let disk = ForgetfulDisk::over(storage, Fault::None);
    let mut directory = open_on(storage, disk.clone()).unwrap();
    disk.put(if is_killed {
        Fault::Cut(calls)
    } else {
        Fault::Once(calls, ErrorKind::Other)
    });
    if write(&directory).is_ok() && !disk.failed() {
        return false;
    }
    disk.put(Fault::None);
    if is_killed {
        drop(directory);
        directory = open_on(storage, disk.clone()).unwrap();
    }
    let told = ask(&directory, asked);
    drop(directory);
    for left in [Left::Nothing, Left::Some(1)] {
        let found = disk.after_a_cut(left);
        let when = format!("{calls} calls, {asked:?}, {left:?}");
        look(storage, &found, &told, &when);
    }
    true
}

/// Somebody took away the stream with the folders that led to it, and it only seems to have gone.
#[test]
fn sto_1_4_a_stream_that_is_told_as_missing_does_not_come_back() {
    let scratch = Scratch::new();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
    let open = || open_on(scratch.path(), disk.clone()).unwrap();
    append(&open(), "m1", 0, &["a"]).unwrap();
    // One that remembers nothing of it.
    let directory = open();
    let mut folder = scratch.path().join("streams/mission/m1");
    disk.remove(&folder.join("000000000001")).unwrap();
    while folder != scratch.path() {
        disk.remove_folder(&folder).unwrap();
        folder.pop();
    }
    let told = ask(&directory, Asked::Read);
    assert!(matches!(&told, Told::Says(texts) if texts.is_empty()));
    drop(directory);
    look(
        scratch.path(),
        &disk.after_a_cut(Left::Nothing),
        &told,
        "gone",
    );
}

#[test]
fn sto_1_4_what_is_told_after_a_call_that_failed_is_on_disk() {
    for asked in ASKED {
        assert!((0..).any(|calls| !try_one(calls, asked, false)));
    }
}

#[test]
fn sto_1_4_what_is_told_after_a_process_was_killed_is_on_disk() {
    for asked in ASKED {
        assert!((0..).any(|calls| !try_one(calls, asked, true)));
    }
}
