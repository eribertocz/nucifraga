//! A full disk (STO-1.10), of space or of files.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::sync::Arc;

use nucifraga_contracts::UtcInstant;
use nucifraga_ports::doubles::FixedClock;
use nucifraga_ports::{Clock, Room, StoreFailure};

use super::forgetful::{Fault, ForgetfulDisk, Left};
use super::invented::{
    Chance, RESERVE, Scratch, Stored, append, clock, events, instant, known, open_on, opened, said,
    stream, written,
};
use crate::layout::path;
use crate::{Directory, Disk, Opened, SystemDisk};

/// A clock that the test and the storage share.
#[derive(Clone)]
struct SharedClock(Arc<FixedClock>);

impl Clock for SharedClock {
    fn now(&self) -> UtcInstant {
        self.0.now()
    }
}

/// Leaves only so much of something.
type Fill = fn(&ForgetfulDisk, usize);

/// How a disk is full.
const FULL: [(Fill, ErrorKind); 3] = [
    (ForgetfulDisk::leave_space, ErrorKind::StorageFull),
    (ForgetfulDisk::leave_space, ErrorKind::QuotaExceeded),
    (ForgetfulDisk::leave_places, ErrorKind::StorageFull),
];

struct Tried {
    disk: ForgetfulDisk,
    clock: SharedClock,
    directory: Directory,
    reserve: std::path::PathBuf,
    /// The last one to go: Windows does not delete the folder of a storage that is open.
    _scratch: Scratch,
}

/// A storage with an event in `m1`.
fn tried() -> Tried {
    let scratch = Scratch::new();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
    let clock = SharedClock(Arc::new(clock()));
    let opened = opened(scratch.path(), disk.clone(), Chance, clock.clone()).unwrap();
    written(&opened.directory, "m1", 0, &["a"]);
    Tried {
        reserve: scratch.path().join("reserve"),
        _scratch: scratch,
        disk,
        clock,
        directory: opened.directory,
    }
}

fn is_whole(disk: &dyn Disk, reserve: &Path) -> bool {
    let space = disk.read(&reserve.join("space")).map(|space| space.len());
    let names = disk.names(reserve).unwrap().len();
    let wanted = RESERVE.files + RESERVE.last_files + 1;
    space.is_ok_and(|space| space == RESERVE.bytes) && names == wanted
}

fn last_act(directory: &Directory, id: &str, after: i64) -> bool {
    let events = events(&["the end"]);
    let stream = stream(id);
    directory
        .append(&stream, known(after), Room::LastActs, &events)
        .is_ok()
}

#[test]
fn sto_1_10_a_full_disk_takes_only_the_last_acts() {
    let refused = Err(StoreFailure::Unavailable);
    for (fill, full) in FULL {
        let one = tried();
        assert!(is_whole(&one.disk, &one.reserve));
        one.disk.say_when_full(full);
        fill(&one.disk, 0);
        for _ in ["the first time", "again"] {
            assert_eq!(append(&one.directory, "m1", 1, &["b"]), refused, "{full:?}");
        }
        let kept = |room| one.directory.keep(&stream("m1"), room, b"a blob");
        assert!(kept(Room::Common).is_err());
        assert!(last_act(&one.directory, "m1", 1), "{full:?}");
        assert_eq!(said(&one.directory, "m1").unwrap(), ["a", "the end"]);
    }
}

/// It is refused alone: whoever has something smaller may still write it.
#[test]
fn sto_1_10_a_common_write_that_does_not_fit_changes_nothing_for_the_others() {
    let one = tried();
    one.disk.leave_space(1000);
    let kept = one.directory.keep(&stream("m1"), Room::Common, &[1; 2000]);
    assert_eq!(kept, Err(StoreFailure::Unavailable));
    assert!(is_whole(&one.disk, &one.reserve));
    written(&one.directory, "m1", 1, &["b"]);
}

/// The last acts use up all that is given back to them, and it is still possible to delete and to start.
#[test]
fn sto_1_10_the_last_files_are_only_for_deleting_and_starting() {
    for (fill, _) in FULL {
        for is_opened_again in [true, false] {
            let one = tried();
            let storage = one.reserve.parent().unwrap().to_owned();
            fill(&one.disk, 0);
            let used =
                (0..).take_while(|number| last_act(&one.directory, &format!("x{number}"), 0));
            assert!(used.count() > 0);
            let last =
                ["last-1", "last-2"].map(|name| one.disk.look(&one.reserve.join(name)).is_ok());
            assert_eq!(last, [true, true]);
            let directory = if is_opened_again {
                drop(one.directory);
                open_on(&storage, one.disk.clone()).unwrap()
            } else {
                one.directory
            };
            assert_eq!(directory.delete(&stream("m1")), Ok(()));
        }
    }
}

/// If there is not room for all, that is made first.
#[test]
fn sto_1_10_a_reserve_that_does_not_fit_still_keeps_what_deleting_needs() {
    let one = tried();
    let copy = one.disk.copied();
    let [storage, reserve] = ["", "reserve"].map(|name| copy.path().join(name));
    fs::remove_dir_all(&reserve).unwrap();
    let disk = ForgetfulDisk::over(&storage, Fault::None);
    // The folder and three files.
    disk.leave_places(4);
    let directory = open_on(&storage, disk).unwrap();
    let used = (1..).take_while(|after| last_act(&directory, "m1", *after));
    assert!(used.count() > 0);
    assert_eq!(directory.delete(&stream("m1")), Ok(()));
}

/// What is strange is told and stays, and the rest of the reserve serves.
#[test]
fn sto_1_10_something_strange_in_the_reserve_prevents_neither_releasing_nor_making_the_rest() {
    for strange in [
        "reserve/0",
        "reserve/2",
        "reserve/space",
        "reserve/zz",
        "reserve/last-1",
    ] {
        for (fill, _) in FULL {
            let one = tried();
            let copy = one.disk.copied();
            let storage = copy.path();
            let place = storage.join(strange);
            if place.exists() {
                fs::remove_file(&place).unwrap();
            }
            fs::create_dir(&place).unwrap();
            let disk = ForgetfulDisk::over(storage, Fault::None);
            let Opened { directory, closed } =
                opened(storage, disk.clone(), Chance, one.clock).unwrap();
            assert_eq!(closed, [StoreFailure::Damaged(path(strange))]);
            written(&directory, "m1", 1, &["b"]);
            fill(&disk, 0);
            assert!(append(&directory, "m1", 2, &["c"]).is_err());
            assert!(
                last_act(&directory, "m1", 2) || strange == "reserve/space",
                "{strange}"
            );
            assert_eq!(directory.delete(&stream("m1")), Ok(()), "{strange}");
        }
    }
}

/// A file, and what may not be read.
#[test]
fn sto_1_10_something_strange_in_the_place_of_the_reserve_closes_nothing_else() {
    for is_denied in [true, false] {
        let one = tried();
        let copy = one.disk.copied();
        let [storage, reserve] = ["", "reserve"].map(|name| copy.path().join(name));
        let fault = if is_denied {
            Fault::Denied("reserve")
        } else {
            fs::remove_dir_all(&reserve).unwrap();
            fs::write(&reserve, "of somebody").unwrap();
            Fault::None
        };
        let disk = ForgetfulDisk::over(&storage, fault);
        let Opened { directory, closed } = opened(&storage, disk, Chance, one.clock).unwrap();
        let kind = if is_denied {
            StoreFailure::Refused
        } else {
            StoreFailure::Damaged
        };
        assert_eq!(closed, [kind(path("reserve"))]);
        written(&directory, "m1", 1, &["b"]);
        assert_eq!(directory.delete(&stream("m1")), Ok(()));
    }
}

/// Whoever is first to find it full may be one of the last acts, also in a new stream, or a deletion.
#[test]
fn sto_1_10_the_reserve_is_released_for_the_act_that_finds_no_room() {
    for (fill, _) in FULL {
        for (id, after) in [("m1", 1), ("m2", 0)] {
            let one = tried();
            fill(&one.disk, 0);
            assert!(last_act(&one.directory, id, after), "{id}");
        }
        let one = tried();
        fill(&one.disk, 0);
        assert_eq!(one.directory.delete(&stream("m1")), Ok(()));
    }
}

#[test]
fn sto_1_10_a_full_disk_is_opened_with_the_room_of_the_reserve() {
    for (fill, _) in FULL {
        let one = tried();
        let storage = one.reserve.parent().unwrap().to_owned();
        drop(one.directory);
        fill(&one.disk, 0);
        let directory = open_on(&storage, one.disk.clone()).unwrap();
        assert!(last_act(&directory, "m1", 1));
        assert_eq!(directory.delete(&stream("m1")), Ok(()));
    }
}

/// Of the time only what passed is looked at, also from one day to the next.
#[test]
fn sto_1_10_it_is_made_again_at_most_once_every_ten_seconds() {
    let one = tried();
    let common = |after| append(&one.directory, "m1", after, &["b"]).is_ok();
    let put = |time| one.clock.0.put(instant(time));
    put("2026-12-23T23:59:55.000Z");
    one.disk.leave_space(0);
    assert!(last_act(&one.directory, "m1", 1));
    one.disk.leave_space(usize::MAX);
    put("2026-12-24T00:00:04.999Z");
    assert!(!common(2), "nine seconds later");
    assert!(!is_whole(&one.disk, &one.reserve));
    put("2026-12-24T00:00:05.000Z");
    assert!(common(2));
    assert!(is_whole(&one.disk, &one.reserve));
}

/// While it does not fit, not even what is small and common is written.
#[test]
fn sto_1_10_nothing_common_is_written_until_it_is_whole_again() {
    let one = tried();
    one.disk.leave_space(0);
    assert!(last_act(&one.directory, "m1", 1));
    one.disk.leave_space(RESERVE.bytes - 1);
    one.clock.0.put(instant("2026-12-23T10:00:10.000Z"));
    assert!(append(&one.directory, "m1", 2, &["b"]).is_err());
    // Neither if there is room an instant later.
    one.disk.leave_space(usize::MAX);
    assert!(append(&one.directory, "m1", 2, &["b"]).is_err());
}

/// It is not for lack of room, so what is common is written, and later it is made.
#[test]
fn sto_1_10_what_the_disk_refuses_of_the_reserve_is_tried_again() {
    let one = tried();
    let copy = one.disk.copied();
    let [storage, reserve] = ["", "reserve"].map(|name| copy.path().join(name));
    fs::remove_file(reserve.join("2")).unwrap();
    let disk = ForgetfulDisk::over(&storage, Fault::Unreadable("reserve/2"));
    let opened = opened(&storage, disk.clone(), Chance, one.clock.clone()).unwrap();
    assert_eq!(opened.closed, [StoreFailure::Refused(path("reserve/2"))]);
    written(&opened.directory, "m1", 1, &["b"]);
    disk.put(Fault::None);
    assert!(!is_whole(&disk, &reserve));
    one.clock.0.put(instant("2026-12-23T10:00:10.000Z"));
    written(&opened.directory, "m1", 2, &["c"]);
    assert!(is_whole(&disk, &reserve));
}

/// A process that is killed in between leaves the others.
#[test]
fn sto_1_10_a_deletion_is_given_only_as_many_files_as_it_needs() {
    for calls in 0.. {
        let one = tried();
        one.disk.leave_places(0);
        let used = (0..).take_while(|number| last_act(&one.directory, &format!("x{number}"), 0));
        assert!(used.count() > 0);
        one.disk.put(Fault::Cut(calls));
        let is_deleted = one.directory.delete(&stream("m1")).is_ok();
        // Whoever comes after the one that was killed looks.
        one.disk.put(Fault::None);
        let last = ["last-1", "last-2"].map(|name| one.disk.look(&one.reserve.join(name)).is_ok());
        assert!(last.contains(&true), "{calls} calls");
        if is_deleted {
            return;
        }
    }
}

/// What deleting used is made again when it ends, and the rest only when it is needed.
#[test]
fn sto_1_10_after_a_deletion_only_the_last_files_are_made_again() {
    let one = tried();
    written(&one.directory, "m2", 0, &["a"]);
    one.disk.leave_space(0);
    let used = (0..).take_while(|number| last_act(&one.directory, &format!("x{number}"), 0));
    assert!(used.count() > 0);
    let last = || ["last-1", "last-2"].map(|name| one.disk.look(&one.reserve.join(name)).is_ok());
    one.disk.put(Fault::FullAtFlush(0));
    assert!(one.directory.delete(&stream("m2")).is_err());
    assert_eq!(last(), [false, false], "nothing fits any more");
    one.disk.put(Fault::None);
    one.disk.leave_space(usize::MAX);
    assert!(last_act(&one.directory, "m1", 1));
    assert_eq!(last(), [false, false], "it was not one of theirs");
    assert_eq!(one.directory.delete(&stream("m2")), Ok(()));
    assert_eq!(last(), [true, true]);
    assert!(one.disk.look(&one.reserve.join("space")).is_err());
    one.clock.0.put(instant("2026-12-23T10:00:10.000Z"));
    written(&one.directory, "m1", 2, &["b"]);
    assert!(is_whole(&one.disk, &one.reserve));
}

/// Some systems say that there is no space only when it is flushed. Without flushing, the reserve would keep nothing.
#[test]
fn sto_1_10_the_space_of_the_reserve_is_really_written() {
    let one = tried();
    let copy = one.disk.copied();
    let [storage, reserve] = ["", "reserve"].map(|name| copy.path().join(name));
    fs::remove_dir_all(&reserve).unwrap();
    let disk = ForgetfulDisk::over(&storage, Fault::FullAtFlush(RESERVE.bytes));
    let directory = open_on(&storage, disk).unwrap();
    assert!(append(&directory, "m1", 1, &["b"]).is_err());
}

/// After any call in which the process that made it is killed, the next one does not believe it before flushing it.
#[test]
fn sto_1_10_a_reserve_that_is_believed_is_on_disk() {
    for calls in 0.. {
        let scratch = Scratch::new();
        let disk = ForgetfulDisk::over(scratch.path(), Fault::Cut(calls));
        let opened = open_on(scratch.path(), disk.clone()).is_ok();
        disk.put(Fault::None);
        let directory = open_on(scratch.path(), disk.clone()).unwrap();
        let is_on_disk = || {
            let found = disk.after_a_cut(Left::Nothing);
            is_whole(&found, &scratch.path().join("reserve"))
        };
        // Before the first write, which flushes the folder of the storage too.
        assert!(is_on_disk(), "{calls} calls");
        written(&directory, "m1", 0, &["a"]);
        assert!(is_on_disk(), "{calls} calls, written");
        if opened {
            return;
        }
    }
}

/// A failure at each call while it is made leaves some of it, and then the disk is full.
#[test]
fn sto_1_10_a_reserve_that_was_half_made_is_released_too() {
    for (fill, _) in FULL {
        for calls in 0.. {
            let one = tried();
            one.disk.leave_space(0);
            assert!(last_act(&one.directory, "m1", 1));
            one.disk.leave_space(usize::MAX);
            one.clock.0.put(instant("2026-12-23T10:00:10.000Z"));
            one.disk.put(Fault::Once(calls, ErrorKind::Other));
            let is_written = append(&one.directory, "m1", 2, &["b"]).is_ok();
            one.disk.put(Fault::None);
            // The empty ones give back no space.
            let has_some = one.disk.look(&one.reserve.join("space")).is_ok();
            fill(&one.disk, 0);
            let after = i64::try_from(said(&one.directory, "m1").unwrap().len()).unwrap();
            assert!(
                last_act(&one.directory, "m1", after) || !has_some,
                "{calls} calls"
            );
            assert_eq!(one.directory.delete(&stream("m1")), Ok(()), "{calls} calls");
            if is_written {
                break;
            }
        }
    }
}

/// With another size and without room for it, what there was is not lost.
#[test]
fn sto_1_10_a_larger_reserve_that_does_not_fit_keeps_the_room_that_there_is() {
    let one = tried();
    let copy = one.disk.copied();
    let [storage, reserve] = ["", "reserve"].map(|name| copy.path().join(name));
    // As if the size of before had been smaller.
    fs::write(reserve.join("space"), vec![0; RESERVE.bytes - 100]).unwrap();
    let disk = ForgetfulDisk::over(&storage, Fault::None);
    disk.leave_space(0);
    let directory = open_on(&storage, disk.clone()).unwrap();
    assert!(!is_whole(&disk, &reserve));
    assert!(append(&directory, "m1", 1, &["b"]).is_err());
    assert!(last_act(&directory, "m1", 1));
}

#[test]
fn sto_1_10_a_reserve_that_lacks_a_file_is_made_again() {
    let one = tried();
    let copy = one.disk.copied();
    let [storage, reserve] = ["", "reserve"].map(|name| copy.path().join(name));
    fs::remove_file(reserve.join("2")).unwrap();
    fs::write(reserve.join("3"), "it is not empty").unwrap();
    drop(open_on(&storage, SystemDisk).unwrap());
    assert!(is_whole(&SystemDisk, &reserve));
    assert_eq!(fs::read(reserve.join("3")).unwrap(), b"");
}

/// Of the right length, and nothing kept: as a copy leaves it that passes over the zeros.
#[cfg(target_os = "linux")]
#[test]
fn sto_1_10_a_reserve_without_its_space_is_made_again() {
    use std::os::unix::fs::MetadataExt;
    let scratch = Scratch::new();
    drop(open_on(scratch.path(), SystemDisk).unwrap());
    let space = scratch.path().join("reserve/space");
    let empty = fs::File::create(&space).unwrap();
    empty.set_len(RESERVE.bytes as u64).unwrap();
    drop(empty);
    assert_eq!(fs::metadata(&space).unwrap().blocks(), 0);
    drop(open_on(scratch.path(), SystemDisk).unwrap());
    assert!(fs::metadata(&space).unwrap().blocks() > 0);
}

/// Not even when it is told after the file has its name: then nothing is written again.
#[test]
fn sto_1_10_that_there_is_no_room_is_never_told_as_damage() {
    for calls in 0.. {
        let one = tried();
        one.disk.put(Fault::Once(calls, ErrorKind::StorageFull));
        let answer = append(&one.directory, "m1", 1, &["b"]);
        if answer.is_ok() {
            return;
        }
        assert_eq!(answer, Err(StoreFailure::Unavailable), "{calls} calls");
    }
}
