//! Whenever the power is cut, what was confirmed is there, and what was half done is whole or is not there (STO-1.4,
//! STO-1.2, FMT-3.4, ENG-1.15).

use std::io::ErrorKind;
use std::path::Path;

use nucifraga_contracts::Hash;
use nucifraga_ports::{Appended, Room, StoreFailure};

use super::forgetful::{Fault, ForgetfulDisk, Left};
use super::invented::{
    Chance, Scratch, Stored, append, clock, events, known, open_on, opened, paths_on, said, stream,
};
use crate::{Directory, Disk};

const IDS: [&str; 2] = ["m1", "m2"];
const BLOB: &[u8] = b"a long text";

/// One thing that somebody asks for.
#[derive(Clone, Copy, Debug)]
enum Act {
    Append(&'static str, &'static [&'static str]),
    Keep(&'static str),
    Delete(&'static str),
}

/// New streams, batches after others, a blob, a deletion, and a stream that is born again.
const ACTS: [Act; 8] = [
    Act::Append("m1", &["a"]),
    Act::Append("m2", &["p"]),
    Act::Keep("m1"),
    Act::Append("m1", &["b", "c"]),
    Act::Delete("m1"),
    Act::Keep("m1"),
    Act::Append("m1", &["d"]),
    Act::Append("m2", &["q"]),
];

/// What there is, as whoever asks believes: what each stream of `IDS` says, and whether `m1` has the blob.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct Held {
    said: [Vec<String>; 2],
    blob: bool,
}

impl Held {
    fn look(directory: &Directory) -> Result<Self, StoreFailure> {
        let blob = directory.blob(&stream("m1"), &Hash::of_bytes(BLOB))?;
        assert!(blob.as_deref().is_none_or(|blob| blob == BLOB));
        Ok(Self {
            said: [said(directory, "m1")?, said(directory, "m2")?],
            blob: blob.is_some(),
        })
    }

    fn after(&self, act: Act) -> Self {
        let mut held = self.clone();
        let place = |id| IDS.iter().position(|one| *one == id).unwrap();
        match act {
            Act::Append(id, texts) => {
                held.said[place(id)].extend(texts.iter().map(|text| (*text).to_owned()));
            }
            Act::Keep(_) => held.blob = true,
            Act::Delete(id) => {
                held.said[place(id)].clear();
                held.blob = false;
            }
        }
        held
    }
}

fn ask(directory: &Directory, act: Act, held: &Held, room: Room) -> Result<(), StoreFailure> {
    match act {
        Act::Append(id, texts) => {
            let place = IDS.iter().position(|one| *one == id).unwrap();
            let after = known(i64::try_from(held.said[place].len()).unwrap());
            let answer = directory.append(&stream(id), after, room, &events(texts))?;
            // Whoever asks has read what there is, and nobody else writes.
            assert!(matches!(answer, Appended::Written(_)), "{answer:?}");
            Ok(())
        }
        Act::Keep(id) => directory.keep(&stream(id), room, BLOB).map(drop),
        Act::Delete(id) => directory.delete(&stream(id)),
    }
}

/// Asks for everything until something fails. It gives what was confirmed, and what there would be with the act that
/// failed.
fn write(storage: &Path, disk: &ForgetfulDisk) -> [Held; 2] {
    let mut held = Held::default();
    let Ok(directory) = open_on(storage, disk.clone()) else {
        return [held.clone(), held];
    };
    for act in ACTS {
        let next = held.after(act);
        if ask(&directory, act, &held, Room::Common).is_err() {
            return [held, next];
        }
        held = next;
    }
    [held.clone(), held]
}

/// Opens what a cut left, and sees that it is one of these two.
fn check(storage: &Path, disk: &ForgetfulDisk, admitted: &[Held; 2], when: &str) {
    let directory = open_on(storage, disk.clone());
    let directory = directory.unwrap_or_else(|failure| panic!("{when}: {failure:?}"));
    let found = Held::look(&directory).unwrap_or_else(|failure| panic!("{when}: {failure:?}"));
    assert!(admitted.contains(&found), "{when}: {found:?}");
    let left = paths_on(disk, storage);
    let half_done = left
        .iter()
        .any(|path| path.contains(".tmp-") || path.ends_with("gone"));
    assert!(!half_done, "{when}: {left:?}");
}

#[test]
fn sto_1_4_what_was_confirmed_is_there_after_a_cut_in_any_call() {
    for calls in 0.. {
        let scratch = Scratch::new();
        let disk = ForgetfulDisk::over(scratch.path(), Fault::Cut(calls));
        let admitted = write(scratch.path(), &disk);
        for left in Left::ALL {
            let found = disk.after_a_cut(left);
            let when = format!("{calls} calls, {left:?}");
            // The next start has to make it.
            assert!(!scratch.path().join("lock").exists(), "{when}");
            check(scratch.path(), &found, &admitted, &when);
        }
        if !disk.failed() {
            return;
        }
    }
}

/// Also if the disk fails once: then it does not open.
#[test]
fn sto_1_4_the_folder_of_the_storage_is_on_disk_when_it_opens() {
    for calls in 0.. {
        let scratch = Scratch::new();
        let disk = ForgetfulDisk::over(scratch.path(), Fault::Once(calls, ErrorKind::Other));
        let storage = scratch.path().join("storage");
        // For the lock, which is of the true system.
        std::fs::create_dir(&storage).unwrap();
        let opened = opened(&storage, disk.clone(), Chance, clock()).is_ok();
        let found = disk.after_a_cut(Left::Nothing);
        let is_there = found.look(&storage.join("format")).is_ok();
        assert!(is_there || !opened, "{calls} calls");
        if !disk.failed() {
            return;
        }
    }
}

/// The time that PRF-1.6 gives is that of these calls, of which two are flushes. The bench `storage` measures it.
#[test]
fn prf_1_6_an_event_after_the_first_one_costs_five_calls_to_the_disk() {
    for (calls, is_written) in [(5, true), (4, false)] {
        let scratch = Scratch::new();
        let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
        let directory = open_on(scratch.path(), disk.clone()).unwrap();
        append(&directory, "m1", 0, &["a"]).unwrap();
        disk.put(Fault::Cut(calls));
        assert_eq!(append(&directory, "m1", 1, &["b"]).is_ok(), is_written);
    }
}

/// Starting again deletes and goes on with what was half done, and it may be cut too.
#[test]
fn sto_1_4_a_second_cut_while_it_starts_again_loses_nothing() {
    for calls in 0.. {
        let scratch = Scratch::new();
        let disk = ForgetfulDisk::over(scratch.path(), Fault::Cut(calls));
        let admitted = write(scratch.path(), &disk);
        for again in 0.. {
            let second = disk.after_a_cut(Left::Some(3));
            second.put(Fault::Cut(again));
            let opened = open_on(scratch.path(), second.clone()).is_ok();
            let left = second.after_a_cut(Left::Some(4));
            let when = format!("{calls} calls and {again}");
            check(scratch.path(), &left, &admitted, &when);
            if opened {
                break;
            }
        }
        if !disk.failed() {
            return;
        }
    }
}

/// The next process begins over what the one that was killed left without flushing, and then the power is cut.
#[test]
fn sto_1_4_a_cut_while_it_starts_after_being_killed_loses_nothing() {
    for calls in 0.. {
        for again in 0.. {
            let scratch = Scratch::new();
            let disk = ForgetfulDisk::over(scratch.path(), Fault::Cut(calls));
            let admitted = write(scratch.path(), &disk);
            if !disk.failed() {
                return;
            }
            disk.put(Fault::Cut(again));
            let opened = open_on(scratch.path(), disk.clone()).is_ok();
            for left in [Left::Nothing, Left::Some(1)] {
                let found = disk.after_a_cut(left);
                let when = format!("{calls} calls and {again}, {left:?}");
                check(scratch.path(), &found, &admitted, &when);
            }
            if opened {
                break;
            }
        }
    }
}

/// Whoever asks reads again and goes on. What they read is kept, and so is what follows. A disk that is full only once is
/// tried again with the space of the last acts, and never writes a thing twice.
#[test]
fn eng_1_4_a_call_that_fails_once_loses_nothing_and_confirms_nothing() {
    let faults: [fn(usize) -> Fault; 3] = [
        |calls| Fault::Once(calls, ErrorKind::Other),
        |calls| Fault::Once(calls, ErrorKind::StorageFull),
        Fault::BlindOnce,
    ];
    for fault in faults {
        assert!((0..).any(|calls| !fails_once(fault(calls))));
    }
}

/// Whether there were so many calls.
fn fails_once(fault: Fault) -> bool {
    let scratch = Scratch::new();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
    drop(open_on(scratch.path(), disk.clone()).unwrap());
    let directory = open_on(scratch.path(), disk.clone()).unwrap();
    disk.put(fault);
    let mut held = Held::default();
    for act in ACTS {
        let next = held.after(act);
        if ask(&directory, act, &held, Room::LastActs).is_ok() {
            held = next;
            continue;
        }
        let found = Held::look(&directory).unwrap();
        assert!(
            [&held, &next].contains(&&found),
            "{fault:?}, {act:?}: {found:?}"
        );
        held = found;
    }
    drop(directory);
    let found = disk.after_a_cut(Left::Nothing);
    let admitted = [held.clone(), held];
    check(scratch.path(), &found, &admitted, &format!("{fault:?}"));
    disk.failed()
}

/// A stream with two batches and a blob, and its deletion, that stops after so many calls. It gives whether it ended.
fn delete_for(calls: usize, storage: &Path) -> (ForgetfulDisk, bool) {
    let disk = ForgetfulDisk::over(storage, Fault::None);
    {
        let directory = open_on(storage, disk.clone()).unwrap();
        append(&directory, "m1", 0, &["a"]).unwrap();
        append(&directory, "m1", 1, &["b"]).unwrap();
        directory.keep(&stream("m1"), Room::Common, BLOB).unwrap();
    }
    let directory = open_on(storage, disk.clone()).unwrap();
    disk.put(Fault::Cut(calls));
    let ended = directory.delete(&stream("m1")).is_ok();
    (disk, ended)
}

/// All of the stream is there or nothing, and in this case no file of it. It gives whether it is there.
fn is_whole(storage: &Path, disk: &ForgetfulDisk, when: &str) -> bool {
    let held = Held::look(&open_on(storage, disk.clone()).unwrap()).unwrap();
    let is_whole = held.blob && held.said[0] == ["a", "b"];
    assert!(is_whole || held == Held::default(), "{when}: {held:?}");
    let has_files = paths_on(disk, storage)
        .iter()
        .any(|path| path.contains("m1"));
    assert_eq!(has_files, is_whole, "{when}");
    is_whole
}

#[test]
fn fmt_3_4_a_deletion_that_was_cut_goes_on_and_ends() {
    for calls in 0.. {
        let scratch = Scratch::new();
        let (disk, ended) = delete_for(calls, scratch.path());
        for left in Left::ALL {
            let found = disk.after_a_cut(left);
            let when = format!("{calls} calls, {left:?}");
            let is_whole = is_whole(scratch.path(), &found, &when);
            assert!(!(is_whole && ended), "{when}");
        }
        if ended {
            return;
        }
    }
}

/// A process that is killed may leave `gone` seen by the next one and not on disk. If that one began by deleting the
/// blobs, a cut would leave the stream whole and without them.
#[test]
fn fmt_3_4_gone_is_on_disk_before_what_it_deletes_also_after_a_killed_process() {
    for calls in 0.. {
        for again in 0.. {
            let scratch = Scratch::new();
            let (disk, ended) = delete_for(calls, scratch.path());
            if ended {
                return;
            }
            disk.put(Fault::Cut(again));
            let opened = open_on(scratch.path(), disk.clone()).is_ok();
            let found = disk.after_a_cut(Left::Nothing);
            let when = format!("{calls} calls and {again}");
            is_whole(scratch.path(), &found, &when);
            if opened {
                break;
            }
        }
    }
}

/// Also on a file system that needs room to take something away, as those that copy what they change.
#[test]
fn sto_1_10_a_deletion_has_the_room_of_the_reserve_in_every_call() {
    for calls in 0.. {
        let scratch = Scratch::new();
        let (disk, _) = delete_for(0, scratch.path());
        disk.put(Fault::None);
        let directory = open_on(scratch.path(), disk.clone()).unwrap();
        disk.put(Fault::Once(calls, ErrorKind::StorageFull));
        assert_eq!(directory.delete(&stream("m1")), Ok(()), "{calls} calls");
        drop(directory);
        let has_failed = disk.failed();
        disk.put(Fault::None);
        assert!(!is_whole(scratch.path(), &disk, "deleted"));
        if !has_failed {
            return;
        }
    }
}

/// The same for a deletion that was cut. The first call is of the folder above, before there is a reserve.
#[test]
fn sto_1_10_the_start_has_the_room_of_the_reserve_to_end_a_deletion() {
    for calls in 1.. {
        let scratch = Scratch::new();
        let (disk, _) = delete_for(0, scratch.path());
        disk.write(&scratch.path().join("streams/mission/m1/gone"), "");
        disk.put(Fault::Once(calls, ErrorKind::StorageFull));
        drop(open_on(scratch.path(), disk.clone()).unwrap());
        let has_failed = disk.failed();
        disk.put(Fault::None);
        assert!(!is_whole(scratch.path(), &disk, "deleted"));
        if !has_failed {
            return;
        }
    }
}
