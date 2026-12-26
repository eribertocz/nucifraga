//! What a backup that was altered is told to be (STO-4.2). Nothing is ever written there.

use nucifraga_contracts::types::backup_1::Backup;
use nucifraga_contracts::{DistinctList, Hash, List, Shape, Text};

use super::forgetful::Fault;
use super::invented::{instant, paths_on};
use super::state::{Place, texts};
use crate::layout::path;
use crate::{Damage, Disk, VerifyFailure};

fn backed_up() -> Place {
    let place = Place::new();
    assert!(place.back_up(Damage::Stops).is_ok());
    // Whoever only looks never needs to write.
    place.disk.put(Fault::ReadOnly);
    place
}

/// The paths that are told.
fn named(place: &Place) -> Vec<String> {
    match place.verify("backup") {
        Err(VerifyFailure::Damaged(paths)) => {
            texts(&paths).into_iter().map(str::to_owned).collect()
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn sto_4_2_one_byte_changed_or_one_file_missing_is_found_and_named() {
    let place = backed_up();
    for name in paths_on(&place.disk, &place.at("backup")) {
        let there = format!("backup/{name}");
        let whole = place.read(&there);
        let is_of_index = name.starts_with("backup.");
        // All of a short one, and some of the others.
        let step = whole.len().div_ceil(40).max(1);
        for at in (0..whole.len()).step_by(step) {
            let mut changed = whole.clone();
            changed[at] ^= 1;
            place.write(&there, changed);
            let named = named(&place);
            assert!(named.contains(&name), "{name}, {at}: {named:?}");
            assert_eq!(named.len(), if is_of_index { 2 } else { 1 }, "{name}, {at}");
        }
        let shorter = &whole[..whole.len() - 1];
        place.write(&there, shorter);
        assert!(named(&place).contains(&name));
        place.write(&there, [&whole[..], b"\n"].concat());
        assert!(named(&place).contains(&name));
        place.disk.put(Fault::None);
        place.disk.remove(&place.at(&there)).unwrap();
        assert_eq!(named(&place), std::slice::from_ref(&name), "{name}");
        place.disk.make_folder(&place.at(&there)).unwrap();
        assert_eq!(
            named(&place),
            std::slice::from_ref(&name),
            "a folder in {name}"
        );
        place.disk.remove_folder(&place.at(&there)).unwrap();
        place.write(&there, whole);
        place.disk.put(Fault::ReadOnly);
        drop(place.verify("backup").unwrap());
    }
}

#[test]
fn sto_4_2_one_file_more_is_found_and_named() {
    let place = backed_up();
    place.disk.put(Fault::None);
    for (name, told) in [
        ("another", "another"),
        ("lock", "lock"),
        ("another/inside", "another/inside"),
        (
            "streams/conversation/c1/000000000009",
            "streams/conversation/c1/000000000009",
        ),
        (
            "streams/feed/r1/000000000001",
            "streams/feed/r1/000000000001",
        ),
        ("keys/ana/grant-1", "keys/ana/grant-1"),
        (
            "streams/conversation/c1/gone",
            "streams/conversation/c1/gone",
        ),
        ("KEYS/_/names", "KEYS/_/names"),
        ("a\nb", "aU+000Ab"),
        ("a\u{2067}b/ ", "aU+2067b/U+0020"),
        (" /a b", "U+0020/a b"),
    ] {
        let there = format!("backup/{name}");
        place.write(&there, "of somebody");
        let named = named(&place);
        assert!(named.contains(&told.to_owned()), "{named:?}");
        place.disk.remove(&place.at(&there)).unwrap();
        drop(place.verify("backup").unwrap());
    }
    for ignored in ["lost+found/a", ".tmp-1", "streams/.tmp-1"] {
        place.write(&format!("backup/{ignored}"), "");
    }
    place.disk.put(Fault::Denied("lost+found"));
    drop(place.verify("backup").unwrap());
}

/// Writes an index with its hash, as somebody who changes both.
fn write_index(place: &Place, backup: &str, index: &[u8]) {
    place.write(&format!("{backup}/backup.json"), index);
    let hash = format!("{}\n", Hash::of_bytes(index).as_str());
    place.write(&format!("{backup}/backup.sha256"), hash);
}

pub(super) fn changed(place: &Place, backup: &str, change: impl FnOnce(&mut Backup)) {
    let mut index = place.index(backup);
    change(&mut index);
    write_index(place, backup, &index.to_json().canonical());
}

#[test]
fn sto_4_2_an_index_that_does_not_agree_with_the_files_is_told() {
    type Change = fn(&mut Backup);
    let cases: [(&str, Change, &[&str]); 7] = [
        (
            "another installation",
            |index| {
                index.installation = Text::ours("3f0c8a52-7d1e-4b6a-9c35-0e2f4a6b8c1d").unwrap();
            },
            &["installation"],
        ),
        (
            "in another order",
            |index| {
                let mut files = index.files.items().to_vec();
                files.swap(0, 1);
                index.files = List::new(files).unwrap();
            },
            &["backup.json"],
        ),
        (
            "one twice",
            |index| {
                let mut files = index.files.items().to_vec();
                files.insert(1, files[1].clone());
                index.files = List::new(files).unwrap();
            },
            &["backup.json"],
        ),
        (
            "without the files of the first level",
            |index| {
                let mut files = index.files.items().to_vec();
                files.retain(|file| file.path.as_str().contains('/'));
                index.files = List::new(files).unwrap();
            },
            &["format", "installation"],
        ),
        (
            "another size",
            |index| {
                let mut files = index.files.items().to_vec();
                files[0].size = nucifraga_contracts::Whole::new(1).unwrap();
                index.files = List::new(files).unwrap();
            },
            &["blobs/"],
        ),
        (
            "a file that is nothing",
            |index| {
                let mut files = index.files.items().to_vec();
                files[0].path = Text::ours("blobs/conversation/c1/0").unwrap();
                index.files = List::new(files).unwrap();
            },
            &["blobs/conversation/c1/0", "blobs/conversation/c1/"],
        ),
        (
            "damage that is not there",
            |index| {
                // It is no fault: only the installation key says that one does not open.
                index.damaged =
                    DistinctList::new(vec![Text::ours("keys/ana/c1").unwrap()]).unwrap();
                index.at = instant("2020-01-01T00:00:00.000Z");
            },
            &[],
        ),
    ];
    for (what, change, expected) in cases {
        let place = backed_up();
        changed(&place, "backup", change);
        if expected.is_empty() {
            let verified = place.verify("backup").unwrap();
            assert_eq!(texts(&verified.damaged), ["keys/ana/c1"]);
            assert_eq!(verified.at.as_str(), "2020-01-01T00:00:00.000Z");
            continue;
        }
        let named = named(&place);
        assert_eq!(named.len(), expected.len(), "{what}: {named:?}");
        for start in expected {
            assert!(
                named.iter().any(|path| path.starts_with(start)),
                "{what}: {named:?}"
            );
        }
    }
}

/// The hash finds what the disk changed. These have a good one, and are not what this version writes.
#[test]
fn sto_4_2_an_index_with_another_form_is_told() {
    let place = backed_up();
    let whole = place.read("backup/backup.json");
    let text = String::from_utf8(whole).unwrap();
    for other in [
        String::new(),
        format!("{text}\n"),
        text.replacen("\"at\"", "\"at\": \"\", \"aa\"", 1),
        text.replacen("nucifraga.backup", "nucifraga.report", 1),
        text.replacen("nucifraga 1", "nucifraga 0", 1),
        text.replacen("\"format\"", "\"../../format\"", 1),
        text.replacen("\"format\"", "\"FORMAT\"", 1),
    ] {
        assert_ne!(other, text);
        write_index(&place, "backup", other.as_bytes());
        assert_eq!(named(&place), ["backup.json"], "{other}");
    }
}

/// Its number is looked at before the rest, which this version may not know how to read.
#[test]
fn fmt_3_6_a_backup_of_a_later_version_is_told_as_such() {
    let place = backed_up();
    let index = br#"{"layout":"nucifraga 2","new":true}"#;
    write_index(&place, "backup", index);
    assert_eq!(place.verify("backup"), Err(VerifyFailure::Newer));
    let place = backed_up();
    place.write("backup/format", "nucifraga 2\n");
    assert_eq!(place.verify("backup"), Err(VerifyFailure::Newer));
}

#[test]
fn sto_4_2_what_is_no_folder_or_no_backup_or_is_not_given_is_told_as_it_is() {
    let place = backed_up();
    assert_eq!(place.verify("nothing"), Err(VerifyFailure::NoFolder));
    assert_eq!(place.verify("backup/format"), Err(VerifyFailure::NoFolder));
    let nothing = VerifyFailure::Damaged(vec![path("backup.json")]);
    assert_eq!(place.verify("apart"), Err(nothing));
    for name in ["names", "backup.json", "keys/ana", "streams/conversation"] {
        place.disk.put(Fault::Denied(name));
        assert_eq!(
            place.verify("backup"),
            Err(VerifyFailure::Unavailable),
            "{name}"
        );
    }
}

/// A name that somebody else gave may be longer than what a report admits.
#[test]
fn sto_4_2_a_very_long_path_is_told_by_its_beginning() {
    let place = backed_up();
    place.disk.put(Fault::None);
    let long = ["a".repeat(200), "b".repeat(200)].join("/");
    place.write(&format!("backup/{long}"), "");
    assert_eq!(named(&place), [long.chars().take(300).collect::<String>()]);
}

/// What was damaged may be so, and not in another way.
#[test]
fn sto_4_12_what_was_already_damaged_is_no_fault_and_what_changed_since_is() {
    let place = Place::new();
    let last = "streams/conversation/c1/000000000004";
    let hole = "streams/conversation/words/000000000002";
    place.harm(&format!("storage/{last}"));
    place
        .disk
        .remove(&place.at(&format!("storage/{hole}")))
        .unwrap();
    assert_eq!(place.back_up(Damage::Stays).unwrap().damaged, 2);
    let verified = place.verify("backup").unwrap();
    assert_eq!(texts(&verified.damaged), [last, hole]);
    place.harm(&format!("backup/{last}"));
    // Its content is again what it was before the damage, and not what the index says.
    assert_eq!(named(&place), [last]);
    place.harm(&format!("backup/{last}"));
    let next = "streams/conversation/words/000000000003";
    place
        .disk
        .remove(&place.at(&format!("backup/{next}")))
        .unwrap();
    assert_eq!(named(&place), [next]);
}

/// `backup` never makes one, but somebody may.
#[test]
fn sto_4_12_a_backup_whose_essential_keys_were_damaged_does_not_serve() {
    use super::invented::KEY;
    use super::state::{COMPANY, outside};
    use crate::{Kept, Place as Into, RestoreFailure, RestoreOrder, restore};
    // An index cannot name the other two.
    for name in ["keys/_/names", COMPANY] {
        // It may also look whole.
        for content in [Some("half"), None] {
            let place = Place::new();
            assert!(place.back_up(Damage::Stops).is_ok());
            if let Some(content) = content {
                place.write(&format!("backup/{name}"), content);
            }
            changed(&place, "backup", |index| {
                index.damaged = DistinctList::new(vec![Text::ours(name).unwrap()]).unwrap();
                let mut files = index.files.items().to_vec();
                let file = files.iter_mut().find(|file| file.path.as_str() == name);
                if let (Some(file), Some(content)) = (file, content) {
                    file.sha256 = Hash::of_bytes(content.as_bytes());
                    file.size = nucifraga_contracts::Whole::new(content.len() as i64).unwrap();
                }
                index.files = List::new(files).unwrap();
            });
            assert_eq!(named(&place), [name], "{content:?}");
            let order = RestoreOrder {
                source: place.at("backup"),
                key: &super::invented::key(KEY),
                place: Into::Storage {
                    path: place.at("storage"),
                    kept: Kept::Prevents,
                },
            };
            let refused = RestoreFailure::Backup(VerifyFailure::Damaged(vec![path(name)]));
            let restored = restore(&order, outside(place.disk.clone()));
            assert_eq!(restored.map_err(|it| it.reason), Err(refused), "{name}");
        }
    }
}

/// It is not that the disk does not answer.
#[test]
fn sto_4_2_a_file_in_the_place_of_a_folder_is_named() {
    for folder in [
        "streams",
        "streams/conversation",
        "keys/ana",
        "blobs/conversation",
    ] {
        let place = Place::new();
        assert!(place.back_up(Damage::Stops).is_ok());
        let there = place.at(&format!("backup/{folder}"));
        place.disk.move_to(&there, &place.at("elsewhere")).unwrap();
        place.disk.write(&there, "a file");
        let named = named(&place);
        assert!(
            named.iter().any(|path| path == folder),
            "{folder}: {named:?}"
        );
    }
}

/// A false one may be of any size, and the index already says that it is wrong.
#[test]
fn sto_4_2_what_is_longer_than_the_index_says_is_not_read() {
    let place = Place::new();
    assert!(place.back_up(Damage::Stops).is_ok());
    let whole = place.state("backup");
    let blob = whole
        .keys()
        .find(|path| path.starts_with("blobs/"))
        .unwrap();
    for name in [
        blob.as_str(),
        "keys/ana/c1",
        "backup.sha256",
        "blobs/conversation/c1/more",
    ] {
        let place = place.again();
        place.write(&format!("backup/{name}"), vec![0; 10_000_000]);
        let before = place.disk.bytes_read();
        assert!(named(&place).iter().any(|path| path == name), "{name}");
        assert!(place.disk.bytes_read() - before < 1_000_000, "{name}");
    }
}
