//! The paths are those of the table, and no other (FMT-3.1).

use nucifraga_contracts::Hash;
use nucifraga_ports::Room;

use super::invented::{Scratch, Stored, open, paths, stream, written};
use crate::layout::{batch, number_of_batch};
use nucifraga_ports::EventNumber;

#[test]
fn fmt_3_1_the_paths_written_are_those_of_the_table() {
    let scratch = Scratch::new();
    let directory = open(scratch.path()).unwrap();
    written(&directory, "m1", 0, &["a", "b"]);
    written(&directory, "m1", 2, &["c"]);
    directory
        .keep(&stream("m1"), Room::Common, b"a blob")
        .unwrap();
    let blob = format!("blobs/mission/m1/{}", Hash::of_bytes(b"a blob").as_str());
    let expected = [
        blob.as_str(),
        "format",
        "installation",
        "keys/_/company-1798020000",
        "keys/_/names",
        "lock",
        "reserve/1",
        "reserve/2",
        "reserve/3",
        "reserve/last-1",
        "reserve/last-2",
        "reserve/space",
        "streams/mission/m1/000000000001",
        "streams/mission/m1/000000000003",
    ];
    assert_eq!(paths(scratch.path()), expected);
}

#[test]
fn fmt_3_1_a_batch_is_named_only_by_its_twelve_digits() {
    let number = EventNumber::new(42).unwrap();
    assert_eq!(batch(number), "000000000042");
    assert_eq!(number_of_batch("000000000042"), Some(number));
    for other in [
        "42",
        "0000000000042",
        "000000000000",
        "+00000000042",
        "gone",
        ".tmp-42",
        "pack",
    ] {
        assert_eq!(number_of_batch(other), None, "{other}");
    }
}
