//! The index of a backup is written and read without holding all of it as a tree. The tree is what says here whether it is
//! done well.

use std::collections::{BTreeMap, BTreeSet};

use nucifraga_contracts::types::backup_1::{Backup, BackupFile};
use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::{Hash, Identifier, Json, List, Shape, Text, Whole};
use nucifraga_ports::StreamName;

use super::invented::instant;
use crate::copy::Written;
use crate::index::{self, Contents};

/// The index of a backup with some streams, and with every list that it has.
fn written(streams: usize) -> Option<Vec<u8>> {
    let mut paths = vec!["format".to_owned(), "installation".to_owned()];
    paths.extend((0..streams).map(|one| format!("streams/mission/m{one}/000000000001")));
    of_paths(paths)
}

fn files(paths: impl IntoIterator<Item = String>) -> BTreeMap<String, Written> {
    let files = paths.into_iter().enumerate().map(|(size, path)| {
        let written = Written {
            size: Whole::new(size.try_into().unwrap()).unwrap(),
            hash: Hash::of_bytes(path.as_bytes()),
        };
        (path, written)
    });
    files.collect()
}

fn of_paths(paths: Vec<String>) -> Option<Vec<u8>> {
    let gone = StreamName {
        kind: StreamKind::Mission,
        id: Identifier::ours("gone").unwrap(),
    };
    Contents {
        at: &instant("2026-12-23T10:00:00.000Z"),
        written: &files(paths),
        installation: Some(&Text::ours("6f1c3b7e-2f0a-4a57-9d3b-0c1f6f1d2e3a").unwrap()),
        damaged: BTreeSet::from([Text::ours("streams/mission/m0/000000000001").unwrap()]),
        left_out: &BTreeSet::from([gone]),
    }
    .canonical()
}

/// What the whole tree says of these bytes.
fn by_tree(bytes: &[u8]) -> Option<Backup> {
    let index = Backup::from_json(Json::read(bytes).ok()?).ok()?;
    let is_in_order = |[one, next]: &[BackupFile; 2]| one.path < next.path;
    let files = index.files.items();
    let is_right = index.to_json().canonical() == bytes && files.array_windows().all(is_in_order);
    is_right.then_some(index)
}

#[test]
fn sto_4_2_the_index_has_the_bytes_of_the_canonical_document() {
    for streams in [0, 1, 2, 7] {
        let bytes = written(streams).unwrap();
        let index = by_tree(&bytes).unwrap();
        assert_eq!(index.files.items().len(), streams + 2);
        assert_eq!(index.to_json().canonical(), bytes);
        assert_eq!(index::read(&bytes), Some(index));
    }
}

/// The storage has one from its beginning, so without it something else is wrong.
#[test]
fn sto_4_2_an_index_without_its_installation_is_not_written() {
    let contents = Contents {
        at: &instant("2026-12-23T10:00:00.000Z"),
        written: &files(["format", "installation"].map(str::to_owned)),
        installation: None,
        damaged: BTreeSet::new(),
        left_out: &BTreeSet::new(),
    };
    assert_eq!(contents.canonical(), None);
}

/// A hundred million files are not written to try it.
#[test]
fn sto_4_2_the_limit_of_the_index_is_that_of_its_contract() {
    let index = by_tree(&written(1).unwrap()).unwrap();
    let counts = [1, 2, 100_000_000, 100_000_001];
    let admitted = counts.map(|count| index::admits(&index.files, count));
    assert_eq!(admitted, [false, true, true, false]);
}

#[test]
fn sto_4_2_an_index_that_the_contract_does_not_admit_is_not_written() {
    assert_eq!(of_paths(vec!["format".to_owned()]), None);
    for place in ["format", "z"] {
        let paths = [place, "installation", "streams/mission/../000000000001"];
        let paths = paths.map(str::to_owned).to_vec();
        assert_eq!(of_paths(paths), None);
    }
}

/// Each byte changed, taken away or repeated, each file moved, and what is around the files too.
#[test]
fn sto_4_2_an_index_is_read_only_if_the_whole_document_is_right() {
    let bytes = written(3).unwrap();
    let same = |bytes: &[u8]| {
        let shown = String::from_utf8_lossy(bytes);
        assert_eq!(index::read(bytes), by_tree(bytes), "{shown}");
    };
    for at in 0..bytes.len() {
        let (before, after) = bytes.split_at(at);
        same(before);
        same(after);
        same(&[before, &after[1..]].concat());
        same(&[before, &after[..1], after].concat());
        for other in *b"\x00 \"\\,:[]{}09az" {
            same(&[before, &[other], &after[1..]].concat());
        }
        same(&[before, &[after[0] ^ 1], &after[1..]].concat());
    }
    let whole = by_tree(&bytes).unwrap();
    let files = whole.files.items();
    for one in 0..files.len() {
        for other in 0..files.len() {
            let mut moved = files.to_vec();
            moved.swap(one, other);
            let mut repeated = files.to_vec();
            repeated[one] = files[other].clone();
            for files in [moved, repeated] {
                let files = List::new(files).unwrap();
                let index = Backup {
                    files,
                    ..whole.clone()
                };
                let bytes = index.to_json().canonical();
                assert_eq!(index::read(&bytes).is_some(), one == other);
                same(&bytes);
            }
        }
    }
}
