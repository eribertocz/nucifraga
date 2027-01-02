//! What the cases of the model do not have: lines, forms and packs.

use serde_json::{Value, json};

use super::shared::{Case, Cases, Folder};
use crate::canonical;
use crate::hash::Hash;

/// An object with its line (FMT-3.9).
pub(super) fn proved(content: &[u8]) -> Vec<u8> {
    [format!("{}\n", Hash::of_bytes(content)).as_bytes(), content].concat()
}

pub(super) fn events(folder: &Folder, path: &str) -> Vec<Value> {
    let bytes = folder.read(path);
    let list: Value = serde_json::from_slice(&bytes[65..]).unwrap();
    list.as_array().unwrap().clone()
}

pub(super) fn write(folder: &Folder, path: &str, events: &[Value]) {
    let list = Value::Array(events.to_vec());
    folder.write(path, &proved(&canonical::write(&list)));
}

/// Joins these batches of a stream in the pack of a month.
fn pack(folder: &Folder, stream: &str, month: &str, batches: &[u64]) {
    let names = batches.iter().map(|from| format!("{stream}/{from:012}"));
    let all: Vec<Value> = names.flat_map(|name| events(folder, &name)).collect();
    write(folder, &format!("{stream}/pack-{month}"), &all);
}

pub(super) fn history() -> Case {
    Cases::named("history")
}

pub(super) fn faults(case: &Case) -> Vec<(&'static str, String)> {
    case.report().faults()
}

pub(super) fn one(form: &'static str, path: &str) -> Vec<(&'static str, String)> {
    vec![(form, path.to_owned())]
}

const SEALS: &str = "streams/seals/_";
pub(super) const CHAIN: &str = "streams/audit/r1";

#[test]
fn fmt_3_8_a_month_in_a_pack_is_read_with_its_loose_batches_and_without_them() {
    let case = history();
    let before = case.report();
    for stream in [SEALS, CHAIN] {
        pack(&case.storage.1, stream, "202701", &[1, 3]);
    }
    assert_eq!(case.report().0, before.0);
    // What is left of a batch that is already in its pack is worth nothing.
    case.storage.1.damage(&format!("{CHAIN}/000000000003"), 9);
    assert_eq!(case.report().0, before.0);
    for stream in [SEALS, CHAIN] {
        for from in [1, 3] {
            case.storage.1.delete(&format!("{stream}/{from:012}"));
        }
    }
    assert_eq!(case.report().0, before.0);
    // The months go in order, and before the batches.
    for stream in [SEALS, CHAIN] {
        pack(&case.storage.1, stream, "202702", &[5]);
        case.storage.1.delete(&format!("{stream}/000000000005"));
    }
    assert_eq!(case.report().0, before.0);
}

#[test]
fn fmt_3_8_a_pack_that_is_damaged_or_lacks_a_batch_is_found() {
    for stream in [SEALS, CHAIN] {
        let case = history();
        pack(&case.storage.1, stream, "202701", &[1, 5]);
        for from in [1, 3, 5] {
            case.storage.1.delete(&format!("{stream}/{from:012}"));
        }
        let missing = format!("{stream}/000000000003");
        assert_eq!(faults(&case), one("missing", &missing));

        let pack = format!("{stream}/pack-202701");
        case.storage.1.damage(&pack, 9);
        assert_eq!(faults(&case)[0], ("altered", pack));
    }
}

#[test]
fn fmt_3_9_one_byte_changed_in_each_kind_of_object_is_found_there() {
    // In the line, and in what follows it.
    for from_end in [1, 200] {
        for path in [
            format!("{CHAIN}/000000000001"),
            format!("{CHAIN}/000000000003"),
            format!("{SEALS}/000000000003"),
        ] {
            let case = history();
            case.storage.1.damage(&path, from_end);
            assert_eq!(faults(&case), one("altered", &path));
        }
    }
    let case = history();
    let path = format!("{CHAIN}/000000000005");
    let length = case.storage.1.read(&path).len();
    case.storage.1.damage(&path, length);
    assert_eq!(faults(&case), one("altered", &path));

    let case = history();
    let blobs = case.storage.1.path.join("blobs/seals/_");
    let mut altered = 0;
    for blob in std::fs::read_dir(blobs).unwrap() {
        let name = blob.unwrap().file_name().into_string().unwrap();
        let path = format!("blobs/seals/_/{name}");
        case.storage.1.damage(&path, 9);
        let found = faults(&case);
        // Only what the last seal names is looked at.
        if !found.is_empty() {
            assert_eq!(found, one("altered", &path));
            altered += 1;
        }
        case.storage.1.damage(&path, 9);
    }
    assert!(altered >= 2, "the index, and a part at least");
}

#[test]
fn fmt_4_5_one_byte_changed_in_a_file_outside_is_found_in_it_and_in_the_one_that_needs_it() {
    let case = history();
    case.outside.1.damage("000000000005-r2.json", 9);
    assert_eq!(
        faults(&case),
        one("altered", "outside/000000000005-r2.json")
    );
    let case = history();
    case.outside.1.damage("000000000003-r1.json", 9);
    let both = ["000000000003-r1", "000000000004-r2"];
    let both = both.map(|name| ("altered", format!("outside/{name}.json")));
    assert_eq!(faults(&case), both);
}

#[test]
fn fmt_4_11_two_things_broken_in_two_parts_are_both_said_in_the_order_of_the_parts() {
    let case = history();
    case.storage.1.delete(&format!("{SEALS}/000000000001"));
    case.storage.1.damage(&format!("{CHAIN}/000000000003"), 9);
    case.storage.1.delete("streams/audit/c1/000000000001");
    case.outside.1.delete("000000000003-r1.json");
    let wanted = [
        ("missing", "streams/seals/_/000000000001"),
        ("missing", "streams/audit/c1"),
        ("altered", "streams/audit/r1/000000000003"),
        ("altered", "outside/000000000004-r2.json"),
    ];
    assert_eq!(
        faults(&case),
        wanted.map(|(form, path)| (form, path.to_owned()))
    );
    let notes = case.report().notes();
    assert_eq!(notes[0], "Alterations or gaps found: 4.");
}

/// A change in the events of a batch, with its line and its canonical form made again.
type Change = fn(&mut Vec<Value>);

#[test]
fn fmt_3_2_a_batch_that_is_not_as_it_has_to_be_is_found() {
    // The batch 3 of a chain has its events 3 and 4.
    let changes: [(&str, Change, &str, &str); 7] = [
        ("empty", Vec::clear, "altered", "000000000003"),
        (
            "another member",
            |events| events[1]["more"] = json!(1),
            "altered",
            "000000000004",
        ),
        (
            "a day that does not exist",
            |events| events[0]["at"] = json!("2027-02-30T00:00:00.000Z"),
            "altered",
            "000000000003",
        ),
        (
            "another kind",
            |events| events[0]["kind"] = json!("work"),
            "altered",
            "000000000003",
        ),
        (
            "an act that is not of the list",
            |events| events[1]["body"]["act"] = json!("none"),
            "altered",
            "000000000004",
        ),
        (
            "without its number",
            |events| events[0]["n"] = json!("3"),
            "altered",
            "000000000003",
        ),
        (
            "more than one MiB",
            |events| events[0]["body"]["act"] = json!("a".repeat(1024 * 1024)),
            "altered",
            "000000000003",
        ),
    ];
    for (name, change, form, place) in changes {
        let case = history();
        let path = format!("{CHAIN}/000000000003");
        let mut all = events(&case.storage.1, &path);
        change(&mut all);
        write(&case.storage.1, &path, &all);
        assert_eq!(
            faults(&case),
            one(form, &format!("{CHAIN}/{place}")),
            "{name}"
        );
    }
    let case = history();
    let all = events(&case.storage.1, &format!("{CHAIN}/000000000003"));
    let many: Vec<Value> = all.iter().cycle().take(501).cloned().collect();
    write(&case.storage.1, &format!("{CHAIN}/000000000003"), &many);
    assert_eq!(
        faults(&case),
        one("altered", &format!("{CHAIN}/000000000003"))
    );
}

#[test]
fn fmt_3_2_what_is_not_in_canonical_form_is_found_although_it_says_the_same() {
    let case = history();
    let path = format!("{CHAIN}/000000000003");
    let all = Value::Array(events(&case.storage.1, &path));
    let pretty = serde_json::to_vec_pretty(&all).unwrap();
    case.storage.1.write(&path, &proved(&pretty));
    assert_eq!(faults(&case), one("altered", &path));
}

#[test]
fn fmt_3_2_a_batch_with_the_name_of_another_event_is_found() {
    for stream in [SEALS, CHAIN] {
        let case = history();
        let bytes = case.storage.1.read(&format!("{stream}/000000000005"));
        case.storage
            .1
            .write(&format!("{stream}/000000000007"), &bytes);
        case.storage.1.delete(&format!("{stream}/000000000005"));
        let place = format!("{stream}/000000000005");
        assert_eq!(faults(&case), one("altered", &place));
    }
}

#[test]
fn fmt_4_11_the_first_two_events_exchanged_are_altered_and_not_missing() {
    let case = history();
    let path = format!("{CHAIN}/000000000001");
    let mut all = events(&case.storage.1, &path);
    all.swap(0, 1);
    write(&case.storage.1, &path, &all);
    assert_eq!(faults(&case), one("altered", &path));
}

#[test]
fn fmt_3_4_a_chain_that_is_being_deleted_is_not_there_unless_the_last_seal_names_it() {
    let case = Cases::named("a whole chain expired");
    let before = case.report();
    assert_eq!(before.exit(), 0);
    case.storage.1.write(&format!("{CHAIN}/gone"), b"");
    assert_eq!(case.report().0, before.0);
    // Half of what it had.
    let old = history();
    let batch = format!("{CHAIN}/000000000003");
    case.storage.1.write(&batch, &old.storage.1.read(&batch));
    assert_eq!(case.report().0, before.0);
    case.storage.1.delete(&format!("{CHAIN}/gone"));
    assert_eq!(
        faults(&case),
        one("missing", &format!("{CHAIN}/000000000001"))
    );

    let case = history();
    case.storage.1.write(&format!("{CHAIN}/gone"), b"");
    assert_eq!(faults(&case), []);
    case.storage.1.damage(&format!("{CHAIN}/000000000003"), 9);
    assert_eq!(faults(&case).len(), 1);
}

#[test]
fn fmt_3_1_an_empty_folder_and_what_is_temporary_are_no_part_of_the_record() {
    let case = history();
    let before = case.report();
    std::fs::create_dir(case.storage.1.path.join("streams/audit/r7")).unwrap();
    case.storage.1.write("streams/audit/r8/.tmp-1", b"half");
    case.storage.1.write(&format!("{SEALS}/.tmp-1"), b"half");
    case.outside.1.write(".tmp-1", b"half");
    case.outside.1.write("ornis-note.json", b"{}");
    assert_eq!(case.report().0, before.0);
}

#[test]
fn fmt_3_1_a_chain_with_a_strange_name_is_said_with_everything_seen() {
    let case = history();
    let bytes = case.storage.1.read("streams/audit/r1/000000000001");
    case.storage
        .1
        .write("streams/audit/ Á\u{200b}/000000000001", &bytes);
    let path = "streams/audit/U+0020ÁU+200B/000000000001";
    assert_eq!(faults(&case), one("altered", path));
}

#[test]
fn fmt_4_1_a_chain_begins_by_naming_itself_and_its_installation() {
    let path = format!("{CHAIN}/000000000001");
    let other = "00000000-7d1e-4b6a-9c35-0e2f4a6b8c1d";
    for (name, value) in [("replica", "r2"), ("installation", other)] {
        let case = history();
        let mut all = events(&case.storage.1, &path);
        all[0]["body"][name] = json!(value);
        // Its `previous` is right, so only what it names is wrong.
        let start = Hash::of_document(&all[0]["body"]).unwrap();
        all[0]["previous"] = json!(start.to_string());
        write(&case.storage.1, &path, &all);
        assert_eq!(faults(&case), one("altered", &path), "{name}");
    }
    let case = history();
    let mut all = events(&case.storage.1, &path);
    all[0]["previous"] = json!("0".repeat(64));
    write(&case.storage.1, &path, &all);
    assert_eq!(faults(&case), one("altered", &path));
}
