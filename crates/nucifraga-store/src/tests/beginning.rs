//! Chains of `audit`: with what they begin, and how they lose their beginning (FMT-4.1, FMT-4.4). And what else is taken away
//! or listed one by one.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use nucifraga_contracts::types::audit_checkpoint_1::AuditCheckpoint;
use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::types::stored_event_1::StoredEventBodyClear;
use nucifraga_contracts::{Hash, Identifier, List, Shape};
use nucifraga_ports::{Appended, Begun, EventNumber, Known, Room, Store, StoreFailure, StreamName};

use super::forgetful::{Fault, ForgetfulDisk, Left};
use super::invented::{
    Scratch, Stored, append, event, events, known, last_of, open, open_on, paths, paths_on, stream,
    written,
};
use crate::Directory;
use crate::layout::path;
use crate::summed::{content, summed};

const FOLDER: &str = "streams/audit/r1";

/// Calculated apart, as `models/record.py` does, with the clock and the replica of the tests.
#[test]
fn fmt_4_1_the_first_event_of_a_chain_has_the_hash_of_the_example() {
    for (seal, expected) in [
        (
            "null".to_owned(),
            "2041ceb63efc6ba1853424106e15816003e2997d52f1a8acf280f8ecb672dbd2",
        ),
        (
            format!("\"{}\"", "ab".repeat(32)),
            "01246c4ae97bcb51cc6774cd782049186b351f0591b30e9444df43aa7f330d9f",
        ),
    ] {
        let start = format!(
            r#"{{"contract": "nucifraga.audit_start", "contract_version": "1.0.0", "installation": "3f0c8a52-7d1e-4b6a-9c35-0e2f4a6b8c1d", "replica": "r1", "seal": {seal}}}"#
        );
        let scratch = Scratch::new();
        let store = open(scratch.path()).unwrap();
        let stream = StreamName::audit(&Identifier::ours("r1").unwrap());
        let mut event = event("");
        event.body = StoredEventBodyClear::read(start.as_bytes()).unwrap();
        let events = List::new(vec![event]).unwrap();
        let answer = Stored::append(&store, &stream, Known::Nothing, Room::Common, &events);
        let Ok(Appended::Written(written)) = answer else {
            panic!("it is not written")
        };
        assert_eq!(written.hashes[0].as_str(), expected);
        let read = Store::read(&store, &stream, Known::Nothing).unwrap();
        assert_eq!(read[0].hash, written.hashes[0]);
    }
}

fn replica() -> Identifier {
    Identifier::ours("r1").unwrap()
}

fn chain() -> StreamName {
    StreamName::audit(&replica())
}

fn number(number: i64) -> EventNumber {
    EventNumber::new(number).unwrap()
}

fn append_to_chain(directory: &Directory, after: i64, texts: &[&str]) {
    let events = events(texts);
    let answer = Stored::append(directory, &chain(), known(after), Room::Common, &events);
    let last = after.checked_add(i64::try_from(texts.len()).unwrap());
    assert_eq!(last_of(&answer.unwrap()), last);
}

/// Six events in the batches 1, 2 to 3, 4, and 5 to 6.
fn write_chain(directory: &Directory) {
    let start = br#"{"contract": "nucifraga.audit_start", "contract_version": "1.0.0", "installation": "3f0c8a52-7d1e-4b6a-9c35-0e2f4a6b8c1d", "replica": "r1", "seal": null}"#;
    let mut first = event("");
    first.body = StoredEventBodyClear::read(start).unwrap();
    let events = List::new(vec![first]).unwrap();
    let answer = Stored::append(directory, &chain(), Known::Nothing, Room::Common, &events);
    assert_eq!(last_of(&answer.unwrap()), Some(1));
    append_to_chain(directory, 1, &["b", "c"]);
    append_to_chain(directory, 3, &["d"]);
    append_to_chain(directory, 4, &["e", "f"]);
}

/// The numbers of the events that are read, in one or in several calls.
fn numbers(directory: &Directory) -> Result<Vec<i64>, StoreFailure> {
    let mut all = Vec::new();
    loop {
        let after = known(all.last().copied().unwrap_or_default());
        let next = Store::read(directory, &chain(), after)?;
        if next.is_empty() {
            return Ok(all);
        }
        all.extend(next.iter().map(|event| event.number.get()));
    }
}

/// The two steps, which the seal goes between.
fn shorten(directory: &Directory, last: i64) -> Result<(), StoreFailure> {
    let begun = directory.begin_after(&replica(), number(last))?;
    assert_eq!(begun, Begun::After(number(last)));
    directory.delete_beginning(&replica(), number(last))
}

fn in_chain(names: &[&str]) -> Vec<String> {
    names
        .iter()
        .map(|name| format!("{FOLDER}/{name}"))
        .collect()
}

fn kept(paths: Vec<String>) -> Vec<String> {
    let mut paths = paths;
    paths.retain(|path| path.starts_with(FOLDER));
    paths
}

#[test]
fn fmt_4_4_a_chain_that_loses_its_beginning_leaves_its_checkpoint() {
    let scratch = Scratch::new();
    let directory = open(scratch.path()).unwrap();
    write_chain(&directory);
    let third = Store::read(&directory, &chain(), known(2)).unwrap()[0].clone();
    shorten(&directory, 1).unwrap();
    shorten(&directory, 3).unwrap();
    let left = ["000000000004", "000000000005", "checkpoint-000000000003"];
    assert_eq!(kept(paths(scratch.path())), in_chain(&left));
    let object = fs::read(scratch.path().join(FOLDER).join(left[2])).unwrap();
    let checkpoint = AuditCheckpoint::read(content(&object).unwrap()).unwrap();
    assert!(checkpoint.n == number(3) && checkpoint.hash == third.hash);
    assert!(checkpoint.replica == replica() && checkpoint.at == third.at);
    let installation = fs::read(scratch.path().join("installation")).unwrap();
    let installation = crate::begin::identifier(&installation);
    assert!(installation == Some(checkpoint.installation));
    // And after starting again.
    drop(directory);
    let directory = open(scratch.path()).unwrap();
    assert_eq!(numbers(&directory), Ok(vec![4, 5, 6]));
    assert_eq!(directory.first(&chain()), Ok(Some(number(4))));
    append_to_chain(&directory, 6, &["g"]);
    assert_eq!(numbers(&directory), Ok(vec![4, 5, 6, 7]));
}

/// What was written with an event that stays does too, and the chain begins with it.
#[test]
fn fmt_4_4_a_batch_goes_whole_or_stays() {
    let scratch = Scratch::new();
    let directory = open(scratch.path()).unwrap();
    write_chain(&directory);
    for (asked, last) in [(2, Some(1)), (2, None), (5, Some(4)), (6, None)] {
        let begun = directory.begin_after(&replica(), number(asked)).unwrap();
        let expected = last.map_or(Begun::NothingGoes, |last| Begun::After(number(last)));
        assert_eq!(begun, expected, "{asked}");
        directory
            .delete_beginning(&replica(), number(asked))
            .unwrap();
    }
    assert_eq!(numbers(&directory), Ok(vec![5, 6]));
    let left = ["000000000005", "checkpoint-000000000004"];
    assert_eq!(kept(paths(scratch.path())), in_chain(&left));
}

/// What a cut left: a chain that is whole from where it begins, and asking again ends it.
fn check_cut(storage: &Path, disk: &ForgetfulDisk, was_said: bool, when: &str) {
    let directory = open_on(storage, disk.clone()).unwrap();
    let found = numbers(&directory).unwrap();
    // Until it is deleted it begins where it did, and then loses one batch after another.
    let whole: [&[i64]; 3] = [&[2, 3, 4, 5, 6], &[4, 5, 6], &[5, 6]];
    let admitted = if was_said { &whole[..] } else { &whole[..1] };
    assert!(admitted.contains(&&*found), "{when}: {found:?}");
    let first = directory.first(&chain()).unwrap();
    assert_eq!(
        first.map(EventNumber::get),
        found.first().copied(),
        "{when}"
    );
    if found != [5, 6] {
        shorten(&directory, 4).unwrap();
    }
    directory.delete_beginning(&replica(), number(4)).unwrap();
    assert_eq!(numbers(&directory), Ok(vec![5, 6]), "{when}");
    let left = ["000000000005", "checkpoint-000000000004"];
    assert_eq!(kept(paths_on(disk, storage)), in_chain(&left), "{when}");
}

#[test]
fn fmt_4_4_a_beginning_whose_deletion_is_cut_after_each_step_loses_nothing_more() {
    let mut halfway = 0;
    for calls in 0.. {
        let scratch = Scratch::new();
        let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
        let directory = open_on(scratch.path(), disk.clone()).unwrap();
        write_chain(&directory);
        shorten(&directory, 1).unwrap();
        disk.put(Fault::Cut(calls));
        let was_said = directory.begin_after(&replica(), number(4)).is_ok();
        let ended = was_said && directory.delete_beginning(&replica(), number(4)).is_ok();
        drop(directory);
        for left in Left::ALL.into_iter().chain((3..9).map(Left::Some)) {
            let found = disk.after_a_cut(left);
            let seen = open_on(scratch.path(), disk.after_a_cut(left)).unwrap();
            halfway += i32::from(numbers(&seen) == Ok(vec![4, 5, 6]));
            drop(seen);
            // Whoever is told that it is said has it sealed.
            let checkpoint = format!("{FOLDER}/checkpoint-000000000004");
            let is_there = paths_on(&found, scratch.path()).contains(&checkpoint);
            assert!(is_there || !was_said, "{calls} calls, {left:?}");
            let when = format!("{calls} calls, {left:?}");
            check_cut(scratch.path(), &found, was_said, &when);
        }
        if ended {
            assert!(halfway > 0);
            return;
        }
    }
}

/// Asks for a step again if the disk refuses one of its calls, and then the power is cut. It gives what is left, and whether
/// there were so many calls.
fn refused_and_cut(
    calls: usize,
    before: fn(&Directory),
    step: fn(&Directory) -> Result<(), StoreFailure>,
) -> (Scratch, ForgetfulDisk, bool) {
    let scratch = Scratch::new();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
    let directory = open_on(scratch.path(), disk.clone()).unwrap();
    write_chain(&directory);
    before(&directory);
    disk.put(Fault::Once(calls, ErrorKind::PermissionDenied));
    step(&directory).or_else(|_| step(&directory)).unwrap();
    let has_failed = disk.failed();
    (scratch, disk, has_failed)
}

fn say(directory: &Directory) -> Result<(), StoreFailure> {
    let begun = directory.begin_after(&replica(), number(4))?;
    assert_eq!(begun, Begun::After(number(4)));
    Ok(())
}

/// Whoever asks again after a refusal, and is answered, has it on disk.
#[test]
fn fmt_4_4_what_is_said_after_a_call_that_the_disk_refused_is_on_disk() {
    let checkpoint = format!("{FOLDER}/checkpoint-000000000004");
    for calls in 0.. {
        let (scratch, disk, has_failed) = refused_and_cut(calls, |_| {}, say);
        let found = disk.after_a_cut(Left::Nothing);
        let left = paths_on(&found, scratch.path());
        assert!(left.contains(&checkpoint), "{calls} calls");
        if !has_failed {
            return;
        }
    }
}

#[test]
fn fmt_4_4_what_is_deleted_after_a_call_that_the_disk_refused_does_not_come_back() {
    for calls in 0.. {
        let (scratch, disk, has_failed) = refused_and_cut(
            calls,
            |directory| say(directory).unwrap(),
            |directory| directory.delete_beginning(&replica(), number(4)),
        );
        for left in Left::ALL {
            let directory = open_on(scratch.path(), disk.after_a_cut(left)).unwrap();
            let found = numbers(&directory);
            assert_eq!(found, Ok(vec![5, 6]), "{calls} calls, {left:?}");
        }
        if !has_failed {
            return;
        }
    }
}

/// The deletion believes the number that it is given and the events, and not the name of a checkpoint that nobody read.
#[test]
fn fmt_4_4_a_damaged_checkpoint_deletes_nothing_more_nor_damages_the_chain() {
    for (damaged, is_said) in [(3, true), (3, false), (4, true), (5, false)] {
        for (content, starts_again) in [
            ("", false),
            ("", true),
            ("rubbish", false),
            ("rubbish", true),
        ] {
            let scratch = Scratch::new();
            let mut directory = open(scratch.path()).unwrap();
            write_chain(&directory);
            if is_said {
                let begun = directory.begin_after(&replica(), number(damaged)).unwrap();
                assert_eq!(begun, Begun::After(number(damaged)));
            }
            let place = format!("{FOLDER}/checkpoint-00000000000{damaged}");
            fs::write(scratch.path().join(place), content).unwrap();
            if starts_again {
                drop(directory);
                directory = open(scratch.path()).unwrap();
            }
            assert_eq!(directory.first(&chain()), Ok(Some(number(1))));
            directory.delete_beginning(&replica(), number(3)).unwrap();
            assert_eq!(
                numbers(&directory),
                Ok(vec![4, 5, 6]),
                "{damaged}: {content}"
            );
        }
    }
}

/// Changes something of a chain that is whole, and then asks for each step in a process that has read nothing. Both say this
/// damage, and nothing is written nor deleted.
fn is_refused(begins: i64, alter: impl Fn(&Path), damaged: &str) {
    for is_deletion in [false, true] {
        let scratch = Scratch::new();
        let directory = open(scratch.path()).unwrap();
        write_chain(&directory);
        if begins > 1 {
            shorten(&directory, begins.saturating_sub(1)).unwrap();
        }
        drop(directory);
        alter(&scratch.path().join(FOLDER));
        let directory = open(scratch.path()).unwrap();
        let before = kept(paths(scratch.path()));
        let refused = if is_deletion {
            directory.delete_beginning(&replica(), number(4))
        } else {
            directory.begin_after(&replica(), number(4)).map(drop)
        };
        let expected = StoreFailure::Damaged(path(&format!("{FOLDER}/{damaged}")));
        assert_eq!(refused, Err(expected), "{damaged}, {is_deletion}");
        assert_eq!(kept(paths(scratch.path())), before, "{damaged}");
    }
}

/// So what was altered is still there to be looked at. The line of its object is right, as whoever alters it would leave it.
#[test]
fn aud_2_2_an_altered_chain_does_not_lose_its_beginning() {
    for (altered, damaged) in [
        ("000000000001", "000000000002"),
        ("000000000002", "000000000002"),
        // The last one that goes: the one that stays says it.
        ("000000000004", "000000000005"),
    ] {
        let alter = |folder: &Path| {
            let place = folder.join(altered);
            let object = fs::read(&place).unwrap();
            let text = String::from_utf8(content(&object).unwrap().to_vec()).unwrap();
            let other = text.replacen("T10:00:00.000Z", "T11:00:00.000Z", 1);
            assert_ne!(text, other);
            fs::write(&place, summed(other.as_bytes())).unwrap();
        };
        is_refused(1, alter, damaged);
    }
}

#[test]
fn fmt_4_4_a_chain_with_a_hole_does_not_lose_its_beginning() {
    for hole in ["000000000002", "000000000004"] {
        let alter = |folder: &Path| fs::remove_file(folder.join(hole)).unwrap();
        is_refused(1, alter, hole);
    }
}

#[test]
fn fmt_4_4_a_chain_whose_own_checkpoint_is_damaged_does_not_lose_its_beginning() {
    let checkpoint = "checkpoint-000000000001";
    let alter = |folder: &Path| fs::write(folder.join(checkpoint), "").unwrap();
    is_refused(2, alter, checkpoint);
}

/// An expiry that was cut before its seal: everything is still read from the old beginning, also by the next process.
#[test]
fn fmt_4_4_a_cut_between_the_checkpoint_and_the_deletion_changes_nothing_that_is_read() {
    let scratch = Scratch::new();
    let mut directory = open(scratch.path()).unwrap();
    write_chain(&directory);
    for begins in [1, 2] {
        let begun = directory.begin_after(&replica(), number(4)).unwrap();
        assert_eq!(begun, Begun::After(number(4)));
        assert_eq!(numbers(&directory), Ok((begins..=6).collect()));
        drop(directory);
        directory = open(scratch.path()).unwrap();
        assert_eq!(numbers(&directory), Ok((begins..=6).collect()));
        assert_eq!(directory.first(&chain()), Ok(Some(number(begins))));
        directory.delete_beginning(&replica(), number(1)).unwrap();
    }
}

/// A full disk that refuses any of its calls once: the reserve gives the room.
#[test]
fn sto_1_10_a_beginning_is_deleted_with_the_room_of_the_reserve() {
    for calls in 0.. {
        let scratch = Scratch::new();
        let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
        let directory = open_on(scratch.path(), disk.clone()).unwrap();
        write_chain(&directory);
        disk.put(Fault::Once(calls, ErrorKind::StorageFull));
        // Only what reads is refused for good, and then it is asked for again.
        if shorten(&directory, 3).is_err() {
            shorten(&directory, 3).unwrap();
        }
        assert_eq!(numbers(&directory), Ok(vec![4, 5, 6]), "{calls} calls");
        if !disk.failed() {
            return;
        }
    }
}

/// A checkpoint that is damaged, of another chain, or that names another event.
#[test]
fn fmt_4_4_a_checkpoint_that_does_not_agree_is_damage() {
    let alter: [fn(&str) -> Vec<u8>; 5] = [
        |text| text.as_bytes().to_vec(),
        |text| summed(text.replace("\"r1\"", "\"r2\"").as_bytes()),
        |text| summed(text.replace("\"n\":3", "\"n\":2").as_bytes()),
        |text| summed(text.replace("\"hash\":\"", "\"hash\": \"").as_bytes()),
        // In its form, and with the hash of something else.
        |text| {
            let (before, hash) = text.split_once("\"hash\":\"").unwrap();
            let other = Hash::of_bytes(b"another event");
            let altered = format!(
                "{before}\"hash\":\"{}{}",
                other.as_str(),
                hash.get(64..).unwrap()
            );
            summed(altered.as_bytes())
        },
    ];
    for alter in alter {
        let scratch = Scratch::new();
        let directory = open(scratch.path()).unwrap();
        write_chain(&directory);
        shorten(&directory, 3).unwrap();
        drop(directory);
        let place = format!("{FOLDER}/checkpoint-000000000003");
        let object = fs::read(scratch.path().join(&place)).unwrap();
        let text = String::from_utf8(content(&object).unwrap().to_vec()).unwrap();
        fs::write(scratch.path().join(&place), alter(&text)).unwrap();
        let directory = open(scratch.path()).unwrap();
        let damaged = StoreFailure::Damaged(path(&place));
        assert_eq!(numbers(&directory), Err(damaged));
    }
}

#[test]
fn fmt_4_4_a_chain_without_its_beginning_nor_its_checkpoint_is_damaged() {
    let scratch = Scratch::new();
    let directory = open(scratch.path()).unwrap();
    write_chain(&directory);
    drop(directory);
    fs::remove_file(scratch.path().join(FOLDER).join("000000000001")).unwrap();
    let directory = open(scratch.path()).unwrap();
    let damaged = StoreFailure::Damaged(path(&format!("{FOLDER}/000000000001")));
    assert_eq!(numbers(&directory), Err(damaged));
}

/// One of a later number is not looked at, whatever it says, and what follows it does not matter.
#[test]
fn fmt_4_4_a_checkpoint_of_a_later_number_says_nothing() {
    let scratch = Scratch::new();
    let directory = open(scratch.path()).unwrap();
    write_chain(&directory);
    shorten(&directory, 3).unwrap();
    for last in ["000000000004", "000000000006", "000000000900"] {
        let place = scratch.path().join(FOLDER);
        fs::write(place.join(format!("checkpoint-{last}")), "").unwrap();
    }
    assert_eq!(numbers(&directory), Ok(vec![4, 5, 6]));
    directory.delete_beginning(&replica(), number(3)).unwrap();
    assert_eq!(numbers(&directory), Ok(vec![4, 5, 6]));
}

/// A false one in the folder of a mandate, or of any other stream (STO-1.7).
#[test]
fn sto_1_7_a_checkpoint_outside_the_record_is_ignored() {
    let scratch = Scratch::new();
    let directory = open(scratch.path()).unwrap();
    written(&directory, "m1", 0, &["1"]);
    written(&directory, "m1", 1, &["2"]);
    let folder = scratch.path().join("streams/mission/m1");
    fs::write(folder.join("checkpoint-000000000001"), "").unwrap();
    assert_eq!(super::invented::said(&directory, "m1").unwrap(), ["1", "2"]);
    assert_eq!(directory.first(&stream("m1")), Ok(Some(number(1))));
    // Nor does it serve for what is missing.
    drop(directory);
    fs::remove_file(folder.join("000000000001")).unwrap();
    let directory = open(scratch.path()).unwrap();
    let missing = StoreFailure::Damaged(path("streams/mission/m1/000000000001"));
    assert_eq!(super::invented::said(&directory, "m1"), Err(missing));
}

/// Without its own start, or with another replica in it, the first event of a chain that is stored is damaged.
#[test]
fn fmt_4_1_a_stored_chain_that_begins_with_something_else_is_damaged() {
    let scratch = Scratch::new();
    let directory = open(scratch.path()).unwrap();
    write_chain(&directory);
    drop(directory);
    let streams = scratch.path().join("streams/audit");
    fs::rename(streams.join("r1"), streams.join("r2")).unwrap();
    let directory = open(scratch.path()).unwrap();
    let other = StreamName::audit(&Identifier::ours("r2").unwrap());
    let first = StoreFailure::Damaged(path("streams/audit/r2/000000000001"));
    assert_eq!(Store::read(&directory, &other, Known::Nothing), Err(first));
}

#[test]
fn fmt_3_4_a_stream_that_is_being_deleted_is_not_listed_and_one_that_is_damaged_is() {
    let scratch = Scratch::new();
    let directory = open(scratch.path()).unwrap();
    for id in ["b", "gone", "a"] {
        written(&directory, id, 0, &["1"]);
    }
    let missions = scratch.path().join("streams/mission");
    fs::write(missions.join("gone/gone"), "").unwrap();
    fs::create_dir(missions.join("empty")).unwrap();
    fs::create_dir(missions.join("half")).unwrap();
    fs::write(missions.join("half/.tmp-1"), "").unwrap();
    fs::write(missions.join("no-folder"), "").unwrap();
    fs::create_dir_all(scratch.path().join(FOLDER)).unwrap();
    let checkpoint = scratch.path().join(FOLDER).join("checkpoint-000000000003");
    fs::write(checkpoint, "").unwrap();
    assert_eq!(directory.streams(StreamKind::Audit), Ok(Vec::new()));
    assert_eq!(directory.first(&chain()), Ok(None));
    let listed = directory.streams(StreamKind::Mission).unwrap();
    assert_eq!(listed, ["a", "b", "no-folder"].map(stream));
    assert_eq!(directory.streams(StreamKind::Watch), Ok(Vec::new()));
}

#[test]
fn fmt_3_4_a_blob_whose_deletion_is_cut_is_whole_or_gone() {
    for calls in 0.. {
        let scratch = Scratch::new();
        let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
        let directory = open_on(scratch.path(), disk.clone()).unwrap();
        append(&directory, "m1", 0, &["a"]).unwrap();
        let keep = |text: &[u8]| Stored::keep(&directory, &stream("m1"), Room::Common, text);
        let [goes, stays] = [keep(b"one").unwrap(), keep(b"other").unwrap()];
        disk.put(Fault::Cut(calls));
        let ended = directory.delete_blob(&stream("m1"), &goes).is_ok();
        drop(directory);
        for left in Left::ALL {
            let found = disk.after_a_cut(left);
            let directory = open_on(scratch.path(), found).unwrap();
            let read = |name| Stored::blob(&directory, &stream("m1"), name).unwrap();
            assert!(read(&goes).is_none_or(|one| !ended && one == b"one"));
            assert_eq!(read(&stays).as_deref(), Some(&b"other"[..]));
        }
        if ended {
            return;
        }
    }
}

/// So a damaged one can be taken away.
#[test]
fn fmt_3_4_a_damaged_blob_is_deleted() {
    let scratch = Scratch::new();
    let directory = open(scratch.path()).unwrap();
    let name = Stored::keep(&directory, &stream("m1"), Room::Common, b"one").unwrap();
    let place = format!("blobs/mission/m1/{}", name.as_str());
    fs::write(scratch.path().join(&place), "another").unwrap();
    let damaged = Err(StoreFailure::Damaged(path(&place)));
    assert_eq!(Stored::blob(&directory, &stream("m1"), &name), damaged);
    assert_eq!(directory.delete_blob(&stream("m1"), &name), Ok(()));
    assert_eq!(Stored::blob(&directory, &stream("m1"), &name), Ok(None));
}
