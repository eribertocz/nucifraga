//! What a backup holds, and what it says of what is damaged (STO-4.1, STO-4.12).

use std::fs;

use nucifraga_contracts::Shape;
use nucifraga_ports::Owner;

use super::forgetful::Fault;
use super::invented::{KEY, Scratch, paths, paths_on};
use super::owned::{SAID, ana, open_on, written};
use super::state::{COMPANY, NEXT_YEAR, OLD_COMPANY, PERSON, Place, TALK, everything_opens, texts};
use super::while_used::Meanwhile;
use crate::layout::path;
use crate::summed::summed;
use crate::{BackupFailure, Damage, Disk, OpenFailure, SystemDisk, Unfit, VerifyFailure};

const ANOTHER: u8 = 0x3c;
const LAST: &str = "streams/conversation/c1/000000000004";
const IN_THE_MIDDLE: &str = "streams/conversation/company/000000000002";

#[test]
fn sto_4_1_a_backup_has_every_file_and_an_index_of_them() {
    let place = Place::new();
    let made = place.back_up(Damage::Stops).unwrap();
    assert_eq!(made.damaged, 0);
    let mut state = place.state("storage");
    assert!(state.len() > 25);
    let copy = place.state("backup");
    assert!(copy == state);
    let index = place.index("backup");
    let bytes = place.read("backup/backup.json");
    assert!(index.to_json().canonical() == bytes);
    let hash = nucifraga_contracts::Hash::of_bytes(&bytes);
    let expected = format!("{}\n", hash.as_str());
    assert_eq!(place.read("backup/backup.sha256"), expected.as_bytes());
    let size = |files: Vec<usize>| files.into_iter().sum::<usize>() as u64;
    let written = [
        state.values().map(Vec::len).collect(),
        vec![bytes.len(), 65],
    ]
    .concat();
    assert_eq!(made.size, size(written));
    for file in index.files.items() {
        let content = state.remove(file.path.as_str()).unwrap();
        assert_eq!(file.size.get(), i64::try_from(content.len()).unwrap());
        assert!(file.sha256 == nucifraga_contracts::Hash::of_bytes(&content));
    }
    assert!(state.is_empty());
    assert_eq!(index.at.as_str(), NEXT_YEAR);
    assert!(index.damaged.items().is_empty() && index.left_out.items().is_empty());
    assert_eq!(place.verify("backup").unwrap().at, index.at);
}

/// Neither what opens another system, nor what is only of this directory or of this moment, nor what was never whole.
#[test]
fn sto_4_1_what_is_of_no_backup_is_not_in_it() {
    let place = Place::new();
    assert!(place.back_up(Damage::Stops).is_ok());
    let expected = place.state("backup");
    let key = place.read("storage/keys/_/names");
    for path in [
        "keys/_/secrets-1",
        "keys/ana/grant-1",
        "streams/feed/r1/000000000001",
        "blobs/feed/r1/a",
        "marks/alive-r1",
        "streams/conversation/c1/.tmp-1",
        "keys/ana/.tmp-1",
        ".tmp-1",
        "of-somebody",
        "replaced/format",
        "restoring/format",
        "lost+found/a",
    ] {
        place.write(&format!("storage/{path}"), &key);
    }
    place.write("destination/lost+found/a", "");
    let made = place.back_up_on(place.disk.clone(), KEY, "destination", Damage::Stops);
    assert_eq!(made.unwrap().damaged, 0);
    assert!(place.state("destination") == expected);
    let mut files = paths_on(&place.disk, &place.at("destination"));
    files.retain(|path| !expected.contains_key(path));
    assert_eq!(files, ["backup.json", "backup.sha256", "lost+found/a"]);
    drop(place.verify("destination").unwrap());
    // Not even in part.
    let installation_key = format!("{KEY:02x}").repeat(32);
    let holds = |content: &Vec<u8>| {
        let mut parts = content.windows(32);
        parts.any(|part| part == [KEY; 32] || part == &installation_key.as_bytes()[..32])
    };
    assert!(!place.state("destination").values().any(holds));
}

#[test]
fn sto_4_1_the_destination_is_empty_or_is_made_and_nothing_of_others_is_touched() {
    let place = Place::new();
    place.write("full/a", "of somebody");
    let made = |destination| place.back_up_on(place.disk.clone(), KEY, destination, Damage::Stops);
    assert_eq!(made("full"), Err(BackupFailure::NotEmpty));
    assert_eq!(paths_on(&place.disk, &place.at("full")), ["a"]);
    assert_eq!(made("not/there"), Err(BackupFailure::Destination));
    assert!(!place.has("not"));
    assert_eq!(made("full/a"), Err(BackupFailure::Destination));
    assert!(made("apart").is_ok() && made("new").is_ok());
    assert_eq!(made("new"), Err(BackupFailure::NotEmpty));
    drop(place.verify("new").unwrap());
}

/// On the true disk, where the program does it.
#[test]
fn sto_4_1_a_backup_is_made_while_the_storage_is_in_use_and_the_lock_of_nobody_is_needed() {
    let scratch = Scratch::new();
    let storage = scratch.path().join("storage");
    let store = open_on(&storage, SystemDisk);
    written(&store, "c1", 0, &Owner::Person(ana(None)), SAID);
    let order = crate::BackupOrder {
        storage,
        key: &super::invented::key(KEY),
        destination: scratch.path().join("backup"),
        damage: Damage::Stops,
    };
    let made = crate::back_up(&order, super::state::outside(SystemDisk));
    assert_eq!(made.unwrap().damaged, 0);
    drop(crate::verify(&order.destination, Box::new(SystemDisk)).unwrap());
    written(&store, "c1", 1, &Owner::Person(ana(None)), SAID);
}

/// Of a storage that is not one, of a later version, or in which something was left half done. Nothing is written.
#[test]
fn sto_4_1_a_storage_that_is_half_done_is_not_copied() {
    const GOOD: &[u8] = b"undo\n-\nformat\n";
    let damaged = |name| OpenFailure::LeftByRestore(path(name));
    let cases: [(&str, &[u8], OpenFailure); 8] = [
        ("changing", b"half", OpenFailure::KeyHalfChanged),
        ("restoring/complete", GOOD, OpenFailure::RestoreHalfDone),
        ("replaced/complete", GOOD, OpenFailure::RestoreHalfDone),
        ("restoring/complete", b"", damaged("restoring/complete")),
        ("replaced/complete", b"", damaged("replaced/complete")),
        ("format", b"nucifraga 2\n", OpenFailure::Newer),
        ("format", b"half", OpenFailure::Damaged(path("format"))),
        ("copying/a", b"", OpenFailure::Damaged(path("copying"))),
    ];
    for (name, content, failure) in cases {
        let place = Place::new();
        place.write(&format!("storage/{name}"), content);
        if content == GOOD {
            let folder = name.trim_end_matches("complete");
            place.write(&format!("storage/{folder}format"), "nucifraga 1\n");
        }
        if name == "copying/a" {
            place
                .disk
                .make_folder(&place.at("storage/copying"))
                .unwrap_or_default();
        }
        for damage in [Damage::Stops, Damage::Stays] {
            let refused = place.back_up(damage);
            assert_eq!(
                refused,
                Err(BackupFailure::Storage(failure.clone())),
                "{name}"
            );
        }
        assert!(!place.has("backup"));
    }
    let place = Place::empty();
    let folder = BackupFailure::Storage(OpenFailure::Damaged(path("format")));
    assert_eq!(place.back_up(Damage::Stops), Err(folder));
    // Not even the file of the lock.
    assert_eq!(paths(&place.at("storage")), [""; 0]);
}

#[test]
fn sto_4_12_with_a_key_that_does_not_open_the_rest_nothing_is_written() {
    let place = Place::new();
    for damage in [Damage::Stops, Damage::Stays] {
        let refused = place.back_up_on(place.disk.clone(), ANOTHER, "backup", damage);
        assert_eq!(refused, Err(BackupFailure::Storage(OpenFailure::Key)));
        // `names` opens, and the one with which everything new is written does not.
        let whole = place.read(&format!("storage/{COMPANY}"));
        let other = place.read("storage/keys/_/names");
        place.write(&format!("storage/{COMPANY}"), other);
        let refused = place.back_up(damage);
        let one = OpenFailure::OneKey(path(COMPANY));
        assert_eq!(refused, Err(BackupFailure::Storage(one)));
        place.write(&format!("storage/{COMPANY}"), whole);
        assert!(!place.has("backup"));
    }
}

/// Something of the storage goes wrong, and this is what is named.
type Harm = (&'static str, fn(&Place), &'static str);

const HARMS: [Harm; 14] = [
    (
        "a blob",
        |place| place.harm(&format!("storage/{}", blob_of(place))),
        "blobs/",
    ),
    (
        "a batch in the middle",
        |place| place.harm(&format!("storage/{IN_THE_MIDDLE}")),
        IN_THE_MIDDLE,
    ),
    (
        "the last batch",
        |place| place.harm(&format!("storage/{LAST}")),
        LAST,
    ),
    (
        "a key with content",
        |place| place.harm(&format!("storage/{TALK}")),
        TALK,
    ),
    (
        "the key of a person",
        |place| place.harm(&format!("storage/{PERSON}")),
        PERSON,
    ),
    (
        "a batch deleted",
        |place| {
            place
                .disk
                .remove(&place.at(&format!("storage/{IN_THE_MIDDLE}")))
                .unwrap()
        },
        IN_THE_MIDDLE,
    ),
    (
        "an old key of the company deleted",
        |place| {
            place
                .disk
                .remove(&place.at(&format!("storage/{OLD_COMPANY}")))
                .unwrap()
        },
        OLD_COMPANY,
    ),
    (
        "a key wrapped by another installation key",
        |place| {
            let other = Place::new();
            // It is whole, and this installation key wraps the one of another path.
            let wrapped = other.read(&format!("storage/{OLD_COMPANY}"));
            place.write(&format!("storage/{PERSON}"), wrapped);
        },
        PERSON,
    ),
    (
        "a batch that follows another one",
        |place| {
            let other = place.read("storage/streams/conversation/words/000000000002");
            place.write(&format!("storage/{IN_THE_MIDDLE}"), other);
        },
        IN_THE_MIDDLE,
    ),
    (
        "a batch that is not canonical",
        |place| {
            let object = place.read(&format!("storage/{IN_THE_MIDDLE}"));
            let object = [&object[65..], b" "].concat();
            place.write(&format!("storage/{IN_THE_MIDDLE}"), summed(&object));
        },
        IN_THE_MIDDLE,
    ),
    (
        "a stream without its beginning",
        |place| {
            let own = place.read("storage/streams/conversation/clear/000000000002");
            place.write("storage/streams/conversation/many/000000000002", own);
        },
        "streams/conversation/many/000000000001",
    ),
    (
        "a folder in the place of a batch",
        |place| {
            place
                .disk
                .remove(&place.at(&format!("storage/{LAST}")))
                .unwrap();
            place
                .disk
                .make_folder(&place.at(&format!("storage/{LAST}")))
                .unwrap();
        },
        LAST,
    ),
    (
        "a file in the place of a stream",
        |place| place.write("storage/streams/conversation/c9", "of somebody"),
        "streams/conversation/c9",
    ),
    (
        "nothing in a batch",
        |place| place.write(&format!("storage/{LAST}"), ""),
        LAST,
    ),
];

fn blob_of(place: &Place) -> String {
    let state = place.state("storage");
    let mut blobs = state.keys().filter(|path| path.starts_with("blobs/"));
    blobs.next().unwrap().clone()
}

#[test]
fn sto_4_12_what_is_damaged_stops_the_backup_and_only_it_is_named() {
    for (what, harm, named) in HARMS {
        let place = Place::new();
        harm(&place);
        let Err(BackupFailure::Unfit(unfit)) = place.back_up(Damage::Stops) else {
            panic!("{what}")
        };
        let [Unfit::Damaged(path)] = unfit.as_slice() else {
            panic!("{what}: {unfit:?}")
        };
        assert!(
            path.as_str().starts_with(named),
            "{what}: {}",
            path.as_str()
        );
        assert!(!place.has("backup"), "{what}");
        // Also where there was a folder.
        place
            .back_up_on(place.disk.clone(), KEY, "apart", Damage::Stops)
            .unwrap_err();
        assert_eq!(paths_on(&place.disk, &place.at("apart")), [""; 0], "{what}");
    }
}

#[test]
fn sto_4_12_with_damage_it_is_copied_as_it_is_and_the_index_says_it() {
    for (what, harm, named) in HARMS {
        let place = Place::new();
        harm(&place);
        assert_eq!(place.back_up(Damage::Stays).unwrap().damaged, 1, "{what}");
        let verified = place.verify("backup").unwrap();
        assert!(texts(&verified.damaged)[0].starts_with(named), "{what}");
        assert_eq!(verified.damaged.len(), 1);
        let mut state = place.state("storage");
        if what == "a folder in the place of a batch" {
            state.insert(LAST.to_owned(), Vec::new());
        }
        assert!(place.state("backup") == state, "{what}");
    }
}

/// Each one of these would leave a backup that nobody could open.
#[test]
fn sto_4_12_without_what_everything_needs_there_is_no_backup() {
    for name in ["installation", "keys/_/names", COMPANY] {
        for is_deleted in [false, true] {
            // Without the last key of the company, the one before is in use.
            if name == COMPANY && is_deleted {
                continue;
            }
            let place = Place::new();
            let there = format!("storage/{name}");
            if is_deleted {
                place.disk.remove(&place.at(&there)).unwrap();
            } else {
                place.harm(&there);
            }
            // Everything is looked at, and what is needed goes first.
            place.harm(&format!("storage/{LAST}"));
            let refused = place.back_up(Damage::Stops);
            let essential = Unfit::Essential(path(name));
            let both = vec![essential.clone(), Unfit::Damaged(path(LAST))];
            assert_eq!(refused, Err(BackupFailure::Unfit(both)), "{name}");
            let refused = place.back_up(Damage::Stays);
            assert_eq!(
                refused,
                Err(BackupFailure::Unfit(vec![essential])),
                "{name}"
            );
            assert!(!place.has("backup"));
        }
    }
}

/// The disk may give it later. If it has to be copied now, an empty file keeps its place, and is damaged too.
#[test]
fn sto_4_12_what_the_disk_does_not_give_is_refused_or_its_place_is_kept() {
    for name in [LAST, TALK] {
        let place = Place::new();
        let denied: &'static str = if name == LAST {
            "c1/000000000004"
        } else {
            "ana/c1"
        };
        place.disk.put(Fault::Denied(denied));
        let refused = place.back_up(Damage::Stops);
        let unfit = vec![Unfit::Refused(path(name))];
        assert_eq!(refused, Err(BackupFailure::Unfit(unfit)));
        assert!(!place.has("backup"));
    }
    // It is read, and nobody else is denied to write its copy.
    let place = Place::new();
    place.disk.put(Fault::Unreadable("storage/keys/ana/c1"));
    assert_eq!(place.back_up(Damage::Stays).unwrap().damaged, 1);
    place.disk.put(Fault::None);
    let verified = place.verify("backup").unwrap();
    assert_eq!(texts(&verified.damaged), [TALK]);
    assert_eq!(place.read(&format!("backup/{TALK}")), b"");
}

/// A stream, all blobs of one, the keys of a person and a kind of streams that nobody may list. Without the last two nobody
/// would know what is left out.
#[test]
fn sto_4_12_a_folder_that_the_disk_does_not_give_is_never_an_empty_one() {
    for (folder, told, may_stay) in [
        (
            "streams/conversation/c1",
            "streams/conversation/c1/000000000005",
            true,
        ),
        ("blobs/conversation/c1", "blobs/conversation/c1", true),
        ("keys/ana", "keys/ana", false),
        ("keys/_", "keys/_", false),
        ("streams/conversation", "streams/conversation", false),
    ] {
        let place = Place::new();
        place
            .disk
            .put(Fault::Denied(["storage/", folder].concat().leak()));
        let unfit = if may_stay {
            Unfit::Refused
        } else {
            Unfit::RefusedEssential
        };
        let refused = Err(BackupFailure::Unfit(vec![unfit(path(told))]));
        assert_eq!(place.back_up(Damage::Stops), refused, "{folder}");
        let stays = place.back_up(Damage::Stays);
        if may_stay {
            assert!(stays.is_ok(), "{folder}: {stays:?}");
            let verified = place.verify("backup").unwrap();
            assert_eq!(texts(&verified.damaged), [told]);
        } else {
            assert_eq!(stays, refused, "{folder}");
        }
    }
}

/// These have to be read.
#[test]
fn sto_4_12_an_essential_file_that_the_disk_does_not_give_makes_no_backup() {
    for name in ["format", "installation", "keys/_/names", COMPANY] {
        let place = Place::new();
        place
            .disk
            .put(Fault::Denied(["storage/", name].concat().leak()));
        for damage in [Damage::Stops, Damage::Stays] {
            let refused = BackupFailure::Unfit(vec![Unfit::RefusedEssential(path(name))]);
            assert_eq!(place.back_up(damage), Err(refused), "{name}");
            assert!(!place.has("backup"));
        }
    }
}

/// It is not copied and is no damage, but whoever made the backup knows it.
#[test]
fn sto_4_12_what_is_of_nobody_is_told_by_its_path() {
    let place = Place::new();
    let strangers = [
        "blobs/conversation/c1/notes",
        "blobs/other/a",
        "keys/Ana/a",
        "keys/ana/A key",
        "of-somebody/a",
        "streams/conversation/C/000000000001",
        "streams/conversation/c1/1",
        "z\n",
        " ",
        "a\u{202e}b",
    ];
    for path in strangers.iter().copied().chain([
        "lost+found/a",
        "marks/alive-r1",
        "reserve/a",
        "replaced/a",
        "streams/feed/r1/anything",
        "streams/conversation/c1/.tmp-1",
        ".tmp-1/a",
    ]) {
        place.write(&format!("storage/{path}"), "of somebody");
    }
    let made = place.back_up(Damage::Stops).unwrap();
    assert_eq!(made.damaged, 0);
    let mut told = texts(&made.not_copied);
    told.sort_unstable();
    let expected = [
        "U+0020",
        "aU+202Eb",
        "blobs/conversation/c1/notes",
        "blobs/other",
        "keys/Ana",
        "keys/ana/A key",
        "of-somebody",
        "streams/conversation/C",
        "streams/conversation/c1/1",
        "zU+000A",
    ];
    assert_eq!(told, expected);
    drop(place.verify("backup").unwrap());
    // A path that is too long is told by its beginning.
    let place = Place::new();
    let name = ["streams/conversation", &"a".repeat(64), &"b".repeat(250)].join("/");
    place.write(&format!("storage/{name}"), "");
    let made = place.back_up(Damage::Stops).unwrap();
    let beginning: String = name.chars().take(300).collect();
    assert_eq!(texts(&made.not_copied), [beginning]);
}

#[test]
fn sto_4_12_a_key_that_was_destroyed_and_a_blob_that_is_not_there_are_no_damage() {
    let place = Place::new();
    let store = place.open_at(NEXT_YEAR);
    nucifraga_ports::Store::destroy(&store, &ana(Some("c1"))).unwrap();
    drop(store);
    place
        .disk
        .remove(&place.at(&format!("storage/{}", blob_of(&place))))
        .unwrap();
    place.disk.remove(&place.at("storage/keys/ana/c2")).unwrap();
    assert_eq!(place.back_up(Damage::Stops).unwrap().damaged, 0);
    drop(place.verify("backup").unwrap());
}

/// A storage in use can be copied, one that is being restored or whose key changes cannot, nor the contrary.
#[test]
fn sto_4_1_whoever_copies_shares_the_lock_and_whoever_changes_has_it_alone() {
    let place = Place::new();
    let files = crate::files::Files {
        storage: place.at("storage"),
        sign: "lock",
        disk: std::sync::Arc::new(SystemDisk),
        randomness: std::sync::Arc::new(super::invented::Chance),
    };
    let share = || crate::lock::Lock::share(&files, "copying");
    let take = || crate::lock::Lock::take(&files, "copying");
    let shared = share().unwrap();
    assert!(place.back_up(Damage::Stops).is_ok());
    assert!(matches!(take(), Err(crate::lock::Unlocked::Held)));
    drop(shared);
    let alone = take().unwrap();
    let locked = BackupFailure::Storage(OpenFailure::Locked);
    let again = place.back_up_on(place.disk.clone(), KEY, "other", Damage::Stops);
    assert_eq!(again, Err(locked));
    drop(alone);
    fs::remove_file(place.at("storage/copying")).unwrap();
}

#[test]
fn sto_4_12_everything_opens_again_with_the_good_key_put_back() {
    let place = Place::new();
    let whole = place.read(&format!("storage/{TALK}"));
    place.harm(&format!("storage/{TALK}"));
    assert!(place.back_up(Damage::Stays).is_ok());
    place.write(&format!("storage/{TALK}"), whole);
    everything_opens(&place.open_at(NEXT_YEAR), "the good key");
    assert!(place.verify("storage") == Err(VerifyFailure::Damaged(vec![path("backup.json")])));
}

/// Whoever reads the stream refuses it by the list of its folder, and a backup follows the numbers: both name the same one.
#[test]
fn sto_4_12_a_batch_that_no_other_one_leads_to_is_damage_for_whoever_reads_and_whoever_copies() {
    // One between two others, one before the last, and one after a hole that has another before it.
    for (extra, deleted) in [(2, None), (5, None), (3, Some(4))] {
        let place = Place::empty();
        let store = place.open_at(NEXT_YEAR);
        super::invented::written(&store, "m1", 0, &["a", "b", "c"]);
        super::invented::written(&store, "m1", 3, &["d", "e", "f"]);
        super::invented::written(&store, "m1", 6, &["g"]);
        for number in 0..5 {
            super::invented::written(&store, "m2", number, &["of another"]);
        }
        drop(store);
        let at = |number: i32| format!("storage/streams/mission/m1/{number:012}");
        // By itself it is right, with the number of its name.
        let other = place.read(&at(extra).replace("m1", "m2"));
        place.write(&at(extra), other);
        if let Some(deleted) = deleted {
            place.disk.remove(&place.at(&at(deleted))).unwrap();
        }
        let store = place.open_at(NEXT_YEAR);
        let read = super::invented::read(&store, "m1").unwrap_err();
        drop(store);
        let Err(BackupFailure::Unfit(unfit)) = place.back_up(Damage::Stops) else {
            panic!("{extra}")
        };
        let extra = path(&format!("streams/mission/m1/{extra:012}"));
        assert!(unfit.contains(&Unfit::Damaged(extra.clone())), "{unfit:?}");
        assert_eq!(unfit.len(), 1 + usize::from(deleted.is_some()));
        let nucifraga_ports::StoreFailure::Damaged(read) = read else {
            panic!("{read:?}")
        };
        assert_eq!(read.as_str(), extra.as_str());
        assert_eq!(place.back_up(Damage::Stays).unwrap().damaged, unfit.len());
        drop(place.verify("backup").unwrap());
        assert!(place.state("backup") == place.state("storage"));
    }
}

/// Nobody knows then what comes after what is damaged.
#[test]
fn sto_4_12_a_damaged_stream_whose_folder_is_not_given_keeps_the_place_of_the_next_one() {
    let place = Place::new();
    place.harm("storage/streams/conversation/c1/000000000004");
    place
        .disk
        .put(Fault::Denied("storage/streams/conversation/c1"));
    assert_eq!(place.back_up(Damage::Stays).unwrap().damaged, 2);
    let verified = place.verify("backup").unwrap();
    let next = "streams/conversation/c1/000000000005";
    assert_eq!(texts(&verified.damaged), [LAST, next]);
}

/// Somebody may have been changing the key until the copy has its lock.
#[test]
fn sto_4_1_the_storage_is_looked_at_again_once_it_is_locked() {
    let place = Place::new();
    place.disk.put(Fault::MadeAtCopying("changing"));
    let half_done = BackupFailure::Storage(OpenFailure::KeyHalfChanged);
    assert_eq!(place.back_up(Damage::Stops), Err(half_done));
    assert!(!place.has("backup"));
}

/// Of the keys of the company, one may be named by a blob and by no event.
#[test]
fn sto_4_12_a_key_that_only_a_blob_names_is_missed() {
    let place = Place::empty();
    super::owned::kept(&place.open_at(super::owned::TODAY), "c1", &Owner::Company);
    written(&place.open_at(NEXT_YEAR), "c1", 0, &Owner::Company, SAID);
    assert!(place.back_up(Damage::Stops).is_ok());
    let key = place.at(&format!("storage/{OLD_COMPANY}"));
    place.disk.remove(&key).unwrap();
    let made = place.back_up_on(place.disk.clone(), KEY, "other", Damage::Stops);
    let missing = vec![Unfit::Damaged(path(OLD_COMPANY))];
    assert_eq!(made, Err(BackupFailure::Unfit(missing)));
}

/// As a folder without permission: it is not listed, and nothing inside is reached. The look at it ends, whatever is told.
#[test]
fn sto_4_12_what_is_inside_a_closed_folder_is_refused_only_once() {
    for (folder, told) in [
        (
            "streams/conversation/c1",
            "streams/conversation/c1/000000000001",
        ),
        ("blobs/conversation/c1", "blobs/conversation/c1"),
    ] {
        let place = Place::new();
        let before = place.state("storage");
        let closed = ["storage/", folder].concat();
        place.disk.put(Fault::Closed(closed.leak()));
        let refused = BackupFailure::Unfit(vec![Unfit::Refused(path(told))]);
        assert_eq!(place.back_up(Damage::Stops), Err(refused));
        assert!(!place.has("backup"));
        assert_eq!(place.back_up(Damage::Stays).unwrap().damaged, 1, "{folder}");
        assert_eq!(texts(&place.verify("backup").unwrap().damaged), [told]);
        let copy = place.state("backup");
        for (path, content) in before.iter().filter(|(path, _)| !path.starts_with(folder)) {
            assert_eq!(copy.get(path), Some(content), "{path}");
        }
    }
}

/// A folder is closed at any moment, also when it is asked whether its stream is being deleted. It is never the destination that
/// fails.
#[test]
fn sto_4_12_what_the_storage_refuses_is_never_told_as_of_the_destination() {
    let whole = Place::new();
    for calls in 0.. {
        let place = whole.again();
        let faulty = place.disk.clone();
        let closed = Fault::Closed("storage/streams/conversation/words");
        let act = Box::new(move || faulty.put(closed));
        let disk = Meanwhile::new(place.disk.clone(), calls, act);
        let made = place.back_up_on(disk.clone(), KEY, "backup", Damage::Stops);
        if !disk.has_acted() {
            assert!(made.is_ok());
            break;
        }
        assert!(
            match &made {
                Ok(_) => true,
                Err(BackupFailure::Unfit(unfit)) =>
                    matches!(&unfit[..], [Unfit::Refused(path)] if path.as_str().starts_with("streams/conversation/words")),
                Err(_) => false,
            },
            "{calls} calls: {made:?}"
        );
    }
}

/// Nobody destroys these, and without them nothing opens.
#[test]
fn sto_4_12_a_destroyed_key_that_everything_needs_is_damaged() {
    let destroyed = crate::keys::destroyed(&super::invented::instant(NEXT_YEAR));
    for name in ["keys/_/names", COMPANY] {
        let place = Place::new();
        place.write(&format!("storage/{name}"), &destroyed);
        let refused = place.back_up(Damage::Stays);
        let essential = Unfit::Essential(path(name));
        assert_eq!(
            refused,
            Err(BackupFailure::Unfit(vec![essential])),
            "{name}"
        );
    }
}
