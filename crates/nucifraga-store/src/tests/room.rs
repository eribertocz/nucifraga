//! A full disk (STO-1.10), of space or of files.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::sync::Arc;

use nucifraga_contracts::UtcInstant;
use nucifraga_ports::doubles::FixedClock;
use nucifraga_ports::{Clock, Room, StoreFailure};

use super::forgetful::{Fault, ForgetfulDisk};
use super::invented::{
    Chance, RESERVE, Scratch, append, clock, events, instant, known, open_on, opened, said, stream,
    written,
};
use crate::{Directory, SystemDisk};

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
    _scratch: Scratch,
    disk: ForgetfulDisk,
    clock: SharedClock,
    directory: Directory,
    reserve: std::path::PathBuf,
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

fn is_whole(reserve: &Path) -> bool {
    let space = fs::metadata(reserve.join("space")).map(|space| space.len());
    let names = fs::read_dir(reserve).unwrap().count();
    space.is_ok_and(|space| space == RESERVE.bytes as u64) && names == RESERVE.files + 1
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
        assert!(is_whole(&one.reserve));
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
    assert!(!common(1));
    one.disk.leave_space(usize::MAX);
    put("2026-12-24T00:00:04.999Z");
    assert!(!common(1), "nine seconds later");
    assert!(!is_whole(&one.reserve));
    put("2026-12-24T00:00:05.000Z");
    assert!(common(1));
    assert!(is_whole(&one.reserve));
}

#[test]
fn sto_1_10_it_is_made_again_after_a_deletion() {
    let one = tried();
    written(&one.directory, "m2", 0, &["a"]);
    one.disk.leave_space(0);
    assert!(append(&one.directory, "m1", 1, &["b"]).is_err());
    one.disk.leave_space(usize::MAX);
    assert_eq!(one.directory.delete(&stream("m2")), Ok(()));
    assert!(is_whole(&one.reserve));
    written(&one.directory, "m1", 1, &["b"]);
}

/// A failure at each call while it is made leaves some of it, and then the disk is full.
#[test]
fn sto_1_10_a_reserve_that_was_half_made_is_released_too() {
    for (fill, _) in FULL {
        for calls in 0.. {
            let one = tried();
            one.disk.leave_space(0);
            assert!(append(&one.directory, "m1", 1, &["b"]).is_err());
            one.disk.leave_space(usize::MAX);
            one.clock.0.put(instant("2026-12-23T10:00:10.000Z"));
            one.disk.put(Fault::Once(calls, ErrorKind::Other));
            let written = append(&one.directory, "m1", 1, &["b"]).is_ok();
            let whole = is_whole(&one.reserve);
            one.disk.put(Fault::None);
            let has_some = fs::read_dir(&one.reserve).unwrap().count() > 0;
            fill(&one.disk, 0);
            let after = i64::try_from(said(&one.directory, "m1").unwrap().len()).unwrap();
            assert!(
                last_act(&one.directory, "m1", after) || !has_some,
                "{calls} calls"
            );
            if written && whole {
                break;
            }
        }
    }
}

/// With another size and without room for it, what there was is not lost.
#[test]
fn sto_1_10_a_larger_reserve_that_does_not_fit_keeps_the_room_that_there_is() {
    let one = tried();
    let storage = one.reserve.parent().unwrap().to_owned();
    drop(one.directory);
    // As if the size of before had been smaller.
    fs::write(one.reserve.join("space"), vec![0; RESERVE.bytes - 100]).unwrap();
    let disk = ForgetfulDisk::over(&storage, Fault::None);
    disk.leave_space(0);
    let directory = open_on(&storage, disk).unwrap();
    assert!(!is_whole(&one.reserve));
    assert!(append(&directory, "m1", 1, &["b"]).is_err());
    assert!(last_act(&directory, "m1", 1));
}

#[test]
fn sto_1_10_a_reserve_that_lacks_a_file_is_made_again() {
    let one = tried();
    let storage = one.reserve.parent().unwrap().to_owned();
    drop(one.directory);
    fs::remove_file(one.reserve.join("2")).unwrap();
    drop(open_on(&storage, SystemDisk).unwrap());
    assert!(is_whole(&one.reserve));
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
