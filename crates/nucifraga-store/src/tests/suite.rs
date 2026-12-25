//! The suite of the port, over the directory (STO-1.1).

use std::sync::Barrier;

use nucifraga_contracts::Code;
use nucifraga_ports::doubles::suite::{CASES_OF_KEYS, CASES_WITHOUT_KEYS};
use nucifraga_ports::{Appended, EventNumber, StoreFailure};

use super::invented::{Scratch, Stored, append, open, said, stream, written};
use crate::OpenFailure;

#[test]
fn sto_1_1_the_directory_passes_the_suite_of_the_port() {
    let scratch = Scratch::new();
    let store = open(scratch.path()).unwrap();
    for (name, case) in CASES_WITHOUT_KEYS.into_iter().chain(CASES_OF_KEYS) {
        assert_eq!(case(&store), Ok(()), "{name}");
        let alone = Scratch::new();
        assert_eq!(case(&open(alone.path()).unwrap()), Ok(()), "{name}, alone");
    }
}

#[test]
fn sto_1_2_of_two_writers_of_the_same_event_one_wins() {
    let scratch = Scratch::new();
    let directory = open(scratch.path()).unwrap();
    written(&directory, "m1", 0, &["1", "2", "3", "4", "5", "6", "7"]);
    let both = Barrier::new(2);
    let write = |text| {
        both.wait();
        append(&directory, "m1", 7, &[text]).unwrap()
    };
    let answers = std::thread::scope(|threads| {
        let writers = ["one", "other"].map(|text| threads.spawn(move || write(text)));
        writers.map(|writer| writer.join().unwrap())
    });
    let eighth = Appended::Written(EventNumber::new(8).unwrap());
    let (winner, loser) = match answers {
        [first, Appended::EndsElsewhere] => (first, "one"),
        [Appended::EndsElsewhere, second] => (second, "other"),
        answers => panic!("{answers:?}"),
    };
    assert_eq!(winner, eighth);
    assert_eq!(said(&directory, "m1").unwrap()[7..], [loser]);
}

#[test]
fn sto_1_2_an_event_is_created_only_after_the_one_before_it() {
    let scratch = Scratch::new();
    let directory = open(scratch.path()).unwrap();
    written(&directory, "m1", 0, &["1", "2", "3", "4", "5", "6", "7"]);
    let answer = append(&directory, "m1", 8, &["9"]).unwrap();
    assert_eq!(answer, Appended::EndsElsewhere);
    assert_eq!(said(&directory, "m1").unwrap().len(), 7);
    let answer = append(&directory, "m2", 1, &["2"]).unwrap();
    assert_eq!(answer, Appended::EndsElsewhere);
    assert_eq!(directory.delete(&stream("m2")), Ok(()));
}

#[test]
fn eng_1_4_every_failure_of_opening_has_its_code() {
    let damaged = StoreFailure::Damaged(crate::layout::path("format"));
    for (failure, code) in [
        (OpenFailure::Locked, Code::StoLocked),
        (OpenFailure::Newer, Code::DelStateNewer),
        (OpenFailure::KindOfDisk, Code::StoUnavailable),
        (damaged.into(), Code::StoDamaged),
        (StoreFailure::Unavailable.into(), Code::StoUnavailable),
    ] {
        assert_eq!(failure.code(), code);
    }
}
