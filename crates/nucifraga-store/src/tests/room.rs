//! A full disk (STO-1.10).

use nucifraga_ports::{Room, StoreFailure};

use super::forgetful::{Fault, ForgetfulDisk};
use super::invented::{RESERVE, Scratch, append, events, known, open_on, said, stream, written};

/// What `installation` and `format` take, and more than what an event does.
const FIRST_FILES: usize = 114;
const ONE_EVENT: usize = 500;

#[test]
fn sto_1_10_a_full_disk_takes_only_the_last_acts() {
    let scratch = Scratch::new();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
    let directory = open_on(scratch.path(), disk.clone()).unwrap();
    let reserve = scratch.path().join("reserve");
    assert_eq!(std::fs::metadata(&reserve).unwrap().len(), RESERVE as u64);
    written(&directory, "m1", 0, &["a"]);
    disk.leave_space(0);

    for _ in ["the first time", "again"] {
        let refused = append(&directory, "m1", 1, &["b"]);
        assert_eq!(refused, Err(StoreFailure::Unavailable));
        assert!(!reserve.exists());
    }
    let kept = |room| directory.keep(&stream("m1"), room, b"a blob");
    assert_eq!(kept(Room::Common), Err(StoreFailure::Unavailable));
    let last = events(&["the end"]);
    let last = directory.append(&stream("m1"), known(1), Room::LastActs, &last);
    assert!(last.is_ok() && kept(Room::LastActs).is_ok());
    assert_eq!(said(&directory, "m1").unwrap(), ["a", "the end"]);

    disk.leave_space(usize::MAX);
    written(&directory, "m1", 2, &["there is space"]);
    assert!(reserve.exists());
}

/// Whoever is first to find it full may be one of the last acts.
#[test]
fn sto_1_10_the_reserve_is_released_for_the_act_that_finds_no_space() {
    let scratch = Scratch::new();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
    let directory = open_on(scratch.path(), disk.clone()).unwrap();
    written(&directory, "m1", 0, &["a"]);
    disk.leave_space(0);
    let last = events(&["the end"]);
    let last = directory.append(&stream("m1"), known(1), Room::LastActs, &last);
    assert!(last.is_ok());
    assert_eq!(directory.delete(&stream("m1")), Ok(()));
}

#[test]
fn sto_1_10_without_space_for_the_reserve_it_opens_for_the_last_acts() {
    let scratch = Scratch::new();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
    disk.leave_space(FIRST_FILES + ONE_EVENT);
    let directory = open_on(scratch.path(), disk.clone()).unwrap();
    assert_eq!(
        append(&directory, "m1", 0, &["a"]),
        Err(StoreFailure::Unavailable)
    );
    let last = directory.append(&stream("m1"), known(0), Room::LastActs, &events(&["a"]));
    assert!(last.is_ok());
}

/// One of another size, because it was cut or because the size was changed, is made again.
#[test]
fn sto_1_10_a_reserve_of_another_size_is_made_again() {
    let scratch = Scratch::new();
    let reserve = scratch.path().join("reserve");
    std::fs::write(&reserve, b"short").unwrap();
    drop(open_on(scratch.path(), crate::SystemDisk).unwrap());
    assert_eq!(std::fs::metadata(&reserve).unwrap().len(), RESERVE as u64);
}
