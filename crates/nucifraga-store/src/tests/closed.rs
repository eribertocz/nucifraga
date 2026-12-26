//! Damage stays where it is (STO-4.13): it closes only what is damaged, with its path, and never prevents the start.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use nucifraga_contracts::Hash;
use nucifraga_ports::{Appended, EventNumber, Room, StoreFailure};

use super::forgetful::{Fault, ForgetfulDisk};
use super::invented::{
    Chance, Scratch, Stored, append, clock, opened, read, said, stream, written,
};
use crate::layout::path;
use crate::{Directory, Disk, Opened, SystemDisk};

const M1: &str = "streams/mission/m1";
const SECOND: &str = "streams/mission/m1/000000000002";

fn damaged(text: &str) -> StoreFailure {
    StoreFailure::Damaged(path(text))
}

fn refused(text: &str) -> StoreFailure {
    StoreFailure::Refused(path(text))
}

/// The storage, and what it says that stays closed.
fn open_closed(storage: &Path, disk: impl Disk + 'static) -> (Directory, Vec<StoreFailure>) {
    let Opened { directory, closed } = opened(storage, disk, Chance, clock()).unwrap();
    (directory, closed)
}

/// Two streams, of which `m1` has three batches, and a blob each.
fn storage() -> Scratch {
    let scratch = Scratch::new();
    let (directory, closed) = open_closed(scratch.path(), SystemDisk);
    assert!(closed.is_empty());
    for text in ["a", "b", "c"].iter().enumerate() {
        written(&directory, "m1", i64::try_from(text.0).unwrap(), &[text.1]);
    }
    written(&directory, "m2", 0, &["a"]);
    for id in ["m1", "m2"] {
        directory
            .keep(&stream(id), Room::Common, b"a blob")
            .unwrap();
    }
    scratch
}

/// The other stream is read, written and deleted.
fn the_rest_works(directory: &Directory) {
    let after = i64::try_from(said(directory, "m2").unwrap().len()).unwrap();
    written(directory, "m2", after, &["more"]);
    assert!(
        directory
            .blob(&stream("m2"), &Hash::of_bytes(b"a blob"))
            .unwrap()
            .is_some()
    );
    written(directory, "m3", 0, &["a"]);
    assert_eq!(directory.delete(&stream("m3")), Ok(()));
}

/// Puts something else in the place of a file or of a folder.
type Exchange = fn(&Path);

fn folder(place: &Path) {
    fs::remove_file(place).unwrap();
    fs::create_dir(place).unwrap();
}

fn link_to_a_folder(place: &Path) {
    fs::remove_file(place).unwrap();
    link(place.parent().unwrap(), place);
}

/// Everything that may be in the place of a file on this system.
fn exchanges() -> Vec<(&'static str, Exchange)> {
    let everywhere: [(&str, Exchange); 2] = [
        ("a folder", folder),
        ("a link to a folder", link_to_a_folder),
    ];
    everywhere.into_iter().chain(only_here()).collect()
}

#[cfg(windows)]
fn only_here() -> [(&'static str, Exchange); 0] {
    []
}

#[cfg(unix)]
fn only_here() -> [(&'static str, Exchange); 3] {
    [
        ("a link to nothing", |place| {
            fs::remove_file(place).unwrap();
            link(Path::new("nothing"), place);
        }),
        ("a link to a good batch", |place| {
            let good = place.with_file_name(".kept");
            fs::rename(place, &good).unwrap();
            link(&good, place);
        }),
        ("a pipe", |place| {
            fs::remove_file(place).unwrap();
            let made = std::process::Command::new("mkfifo").arg(place).status();
            assert!(made.unwrap().success());
        }),
    ]
}

#[test]
fn sto_4_13_what_is_not_a_file_in_the_place_of_a_batch_closes_only_its_stream() {
    for (what, exchange) in exchanges() {
        let scratch = storage();
        exchange(&scratch.path().join(SECOND));
        let (directory, _) = open_closed(scratch.path(), SystemDisk);
        assert_eq!(read(&directory, "m1"), Err(damaged(SECOND)), "{what}");
        // From when it is seen, nobody writes in it.
        assert_eq!(
            append(&directory, "m1", 3, &["d"]),
            Err(damaged(SECOND)),
            "{what}"
        );
        let kept = directory.keep(&stream("m1"), Room::LastActs, b"other");
        assert_eq!(kept, Err(damaged(SECOND)), "{what}");
        the_rest_works(&directory);
    }
}

#[test]
fn sto_4_13_what_is_not_a_file_in_the_place_of_a_blob_closes_only_that_blob() {
    let name = Hash::of_bytes(b"a blob");
    let blob = format!("blobs/mission/m1/{}", name.as_str());
    for (what, exchange) in exchanges() {
        let scratch = storage();
        exchange(&scratch.path().join(&blob));
        let (directory, _) = open_closed(scratch.path(), SystemDisk);
        assert_eq!(
            directory.blob(&stream("m1"), &name),
            Err(damaged(&blob)),
            "{what}"
        );
        written(&directory, "m1", 3, &["d"]);
        the_rest_works(&directory);
    }
}

#[test]
fn sto_4_13_what_the_disk_refuses_is_told_with_its_path_and_not_as_damage() {
    let faults: [fn(&'static str) -> Fault; 2] = [Fault::Denied, Fault::Unreadable];
    for fault in faults {
        for (name, closed) in [("m1/000000000002", SECOND), ("m1", M1)] {
            let scratch = storage();
            let disk = ForgetfulDisk::over(scratch.path(), fault(name));
            let (directory, told) = open_closed(scratch.path(), disk);
            // A folder that is not read is seen by the start.
            assert_eq!(told.contains(&refused(M1)), name == "m1");
            assert_eq!(read(&directory, "m1"), Err(refused(closed)));
            the_rest_works(&directory);
        }
    }
}

/// Who writes and who deletes are told which path too.
#[test]
fn sto_4_13_every_operation_says_the_path_of_what_it_may_not_touch() {
    let scratch = storage();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
    let (directory, _) = open_closed(scratch.path(), disk.clone());
    disk.put(Fault::Denied("blobs/mission/m1"));
    let kept = directory.keep(&stream("m1"), Room::Common, b"another");
    assert_eq!(kept, Err(refused("blobs/mission/m1")));
    disk.put(Fault::Denied(M1));
    assert_eq!(directory.delete(&stream("m1")), Err(refused(M1)));
}

/// What was half done in a stream that cannot be read closes only that stream.
#[test]
fn sto_4_13_a_deletion_over_a_part_of_the_disk_that_fails_does_not_prevent_the_start() {
    for name in ["mission/m1", "m1/000000000002", "blobs/mission/m1"] {
        let scratch = storage();
        fs::write(scratch.path().join(M1).join("gone"), "").unwrap();
        let disk = ForgetfulDisk::over(scratch.path(), Fault::Unreadable(name));
        let (directory, closed) = open_closed(scratch.path(), disk);
        assert!(closed.iter().all(
            |one| matches!(one, StoreFailure::Refused(path) if path.as_str().contains("mission/m1"))
        ));
        assert!(!closed.is_empty(), "{name}");
        assert!(append(&directory, "m1", 0, &["a"]).is_err());
        the_rest_works(&directory);
    }
}

/// A file that is in use, or in a part of the disk that fails, closes only what it is of.
#[test]
fn sto_4_13_a_file_that_cannot_be_taken_away_does_not_prevent_the_start() {
    for of_somebody in [
        "streams/mission/m1/.tmp-1",
        "blobs/mission/m1/.tmp-1",
        ".tmp-1",
    ] {
        let scratch = storage();
        fs::write(scratch.path().join(of_somebody), "").unwrap();
        let disk = ForgetfulDisk::over(scratch.path(), Fault::Unreadable(".tmp-1"));
        let (directory, closed) = open_closed(scratch.path(), disk);
        assert_eq!(closed, [refused(of_somebody)]);
        the_rest_works(&directory);
    }
}

/// Nothing of it is damaged, and when somebody writes again everything goes on.
#[test]
fn sto_4_13_a_disk_where_nobody_writes_damages_nothing() {
    let scratch = storage();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
    let (directory, _) = open_closed(scratch.path(), disk.clone());
    disk.put(Fault::ReadOnly);
    assert_eq!(append(&directory, "m1", 3, &["d"]), Err(refused(M1)));
    assert_eq!(directory.delete(&stream("m1")), Err(refused(M1)));
    disk.put(Fault::None);
    written(&directory, "m1", 3, &["d"]);
}

/// The mark goes first, so nobody reads the events any more, and they are taken away.
#[test]
fn sto_4_13_a_deletion_takes_the_events_away_although_the_blobs_cannot_be_reached() {
    let scratch = storage();
    fs::remove_dir_all(scratch.path().join("blobs")).unwrap();
    fs::write(scratch.path().join("blobs"), "of somebody").unwrap();
    let (directory, _) = open_closed(scratch.path(), SystemDisk);
    let of_blobs = Err(damaged("blobs/mission/m1"));
    assert_eq!(directory.delete(&stream("m1")), of_blobs);
    assert!(!scratch.path().join(SECOND).exists());
    assert_eq!(read(&directory, "m1").map(drop), of_blobs);
    fs::remove_file(scratch.path().join("blobs")).unwrap();
    assert_eq!(read(&directory, "m1"), Ok(Vec::new()));
}

/// They may be of a person who asked for it.
#[test]
fn sto_4_13_a_deletion_takes_away_all_that_it_can_before_telling_what_it_could_not() {
    let scratch = storage();
    let first = format!("{M1}/000000000001");
    folder(&scratch.path().join(&first));
    let blobs = "blobs/mission/m1/a folder";
    fs::create_dir(scratch.path().join(blobs)).unwrap();
    let (directory, _) = open_closed(scratch.path(), SystemDisk);
    assert_eq!(directory.delete(&stream("m1")), Err(damaged(blobs)));
    let left = super::invented::paths(scratch.path());
    let left: Vec<_> = left.iter().filter(|path| path.contains("m1/")).collect();
    assert_eq!(left, [&format!("{M1}/gone")]);
}

/// That it is full does not hide which thing it refuses.
#[test]
fn sto_4_13_a_full_disk_says_what_it_refuses_too() {
    let scratch = storage();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
    let (directory, _) = open_closed(scratch.path(), disk.clone());
    disk.leave_places(0);
    disk.put(Fault::Unreadable("m1/000000000002"));
    assert_eq!(read(&directory, "m1"), Err(refused(SECOND)));
}

/// That there is no room goes before what is strange, because with room more can be taken away.
#[test]
fn sto_4_13_a_deletion_with_something_strange_has_its_room_too() {
    let blobs = "blobs/mission/m1/a folder";
    for calls in 0.. {
        let scratch = storage();
        fs::create_dir(scratch.path().join(blobs)).unwrap();
        let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
        let (directory, _) = open_closed(scratch.path(), disk.clone());
        disk.put(Fault::Once(calls, ErrorKind::StorageFull));
        assert_eq!(
            directory.delete(&stream("m1")),
            Err(damaged(blobs)),
            "{calls} calls"
        );
        let has_failed = disk.failed();
        disk.put(Fault::None);
        let left = super::invented::paths_on(&disk, scratch.path());
        let left = left.iter().filter(|path| path.contains("m1/"));
        assert_eq!(left.count(), 1, "{calls} calls");
        if !has_failed {
            return;
        }
    }
}

#[test]
fn sto_1_4_the_reserve_is_not_made_where_a_link_leads() {
    let scratch = storage();
    let elsewhere = Scratch::new();
    let reserve = scratch.path().join("reserve");
    fs::remove_dir_all(&reserve).unwrap();
    link(elsewhere.path(), &reserve);
    let (directory, closed) = open_closed(scratch.path(), SystemDisk);
    assert_eq!(closed, [damaged("reserve")]);
    the_rest_works(&directory);
    assert_eq!(fs::read_dir(elsewhere.path()).unwrap().count(), 0);
}

/// While it lasts, everybody is told which path and nobody writes there. When it passes, the stream is as it was.
#[test]
fn sto_4_13_what_the_disk_refuses_is_tried_again_by_the_next_operation() {
    for fault in [
        Fault::Denied("m1/000000000002"),
        Fault::Unreadable("m1/000000000002"),
    ] {
        let scratch = storage();
        let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
        let (directory, _) = open_closed(scratch.path(), disk.clone());
        disk.put(fault);
        assert_eq!(read(&directory, "m1"), Err(refused(SECOND)));
        assert_eq!(append(&directory, "m1", 3, &["d"]), Err(refused(SECOND)));
        let kept = directory.keep(&stream("m1"), Room::Common, b"another");
        assert_eq!(kept, Err(refused(SECOND)));
        disk.put(Fault::None);
        written(&directory, "m1", 3, &["d"]);
        let read_before = disk.bytes_read();
        written(&directory, "m1", 4, &["e"]);
        assert_eq!(disk.bytes_read(), read_before, "it is tried only once");
        assert_eq!(said(&directory, "m1").unwrap(), ["a", "b", "c", "d", "e"]);
    }
}

/// It may be right the next time that it is read, and nobody knows which one to believe.
#[test]
fn sto_4_13_what_was_read_and_is_wrong_is_remembered() {
    for number in [2, 3] {
        let scratch = storage();
        let wrong = format!("{M1}/{number:012}");
        let place = scratch.path().join(&wrong);
        let right = fs::read(&place).unwrap();
        fs::write(&place, "").unwrap();
        let (directory, _) = open_closed(scratch.path(), SystemDisk);
        assert_eq!(read(&directory, "m1"), Err(damaged(&wrong)));
        fs::write(&place, right).unwrap();
        assert_eq!(read(&directory, "m1"), Err(damaged(&wrong)));
        assert_eq!(append(&directory, "m1", 3, &["d"]), Err(damaged(&wrong)));
    }
}

/// One that somebody asks for.
type Operation = fn(&Directory) -> Result<(), StoreFailure>;

#[test]
fn fmt_3_4_a_deletion_that_the_disk_refuses_is_ended_by_the_next_operation() {
    let next: [Operation; 4] = [
        |directory| read(directory, "m1").map(|events| assert_eq!(events, [])),
        |directory| {
            let blob = directory.blob(&stream("m1"), &Hash::of_bytes(b"a blob"));
            blob.map(|blob| assert_eq!(blob, None))
        },
        |directory| append(directory, "m1", 0, &["new"]).map(drop),
        |directory| directory.delete(&stream("m1")),
    ];
    for operation in next {
        let scratch = storage();
        let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
        let (directory, _) = open_closed(scratch.path(), disk.clone());
        disk.put(Fault::Unreadable("m1/000000000002"));
        assert_eq!(directory.delete(&stream("m1")), Err(refused(SECOND)));
        assert_eq!(operation(&directory), Err(refused(SECOND)));
        disk.put(Fault::None);
        assert_eq!(operation(&directory), Ok(()));
        assert!(disk.look(&scratch.path().join(SECOND)).is_err());
    }
}

/// What is missing then is not damage: it is of a deletion that was begun.
#[test]
fn sto_4_13_a_deletion_that_is_refused_after_a_read_is_not_taken_for_damage() {
    let next: [Operation; 3] = [
        |directory| read(directory, "m1").map(|events| assert_eq!(events, [])),
        |directory| append(directory, "m1", 0, &["new"]).map(drop),
        |directory| {
            assert_eq!(super::invented::tidied(directory), []);
            read(directory, "m1").map(|events| assert_eq!(events, []))
        },
    ];
    for operation in next {
        let scratch = storage();
        let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
        let (directory, _) = open_closed(scratch.path(), disk.clone());
        let first = format!("{M1}/000000000001");
        disk.put(Fault::Unreadable("m1/000000000001"));
        assert_eq!(read(&directory, "m1").map(drop), Err(refused(&first)));
        disk.put(Fault::Unreadable("m1/000000000002"));
        assert_eq!(directory.delete(&stream("m1")), Err(refused(SECOND)));
        disk.put(Fault::None);
        assert_eq!(operation(&directory), Ok(()));
        assert!(disk.look(&scratch.path().join(SECOND)).is_err());
    }
}

/// The start could not delete what was never whole, and later it can.
#[test]
fn sto_4_13_a_stream_that_the_start_left_pending_is_used_when_it_passes() {
    let scratch = storage();
    let unfinished = format!("{M1}/.tmp-1");
    fs::write(scratch.path().join(&unfinished), "").unwrap();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::Unreadable(".tmp-1"));
    let (directory, closed) = open_closed(scratch.path(), disk.clone());
    assert_eq!(closed, [refused(&unfinished)]);
    assert_eq!(
        append(&directory, "m1", 3, &["d"]),
        Err(refused(&unfinished))
    );
    disk.put(Fault::None);
    written(&directory, "m1", 3, &["d"]);
    assert!(disk.look(&scratch.path().join(&unfinished)).is_err());
}

/// Otherwise its blobs would go and its events would stay.
#[test]
fn fmt_3_4_nothing_is_deleted_if_gone_cannot_be_written() {
    let scratch = storage();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
    let (directory, _) = open_closed(scratch.path(), disk.clone());
    disk.put(Fault::Denied("gone"));
    assert!(directory.delete(&stream("m1")).is_err());
    drop(directory);
    disk.put(Fault::None);
    let (directory, _) = open_closed(scratch.path(), disk);
    assert_eq!(said(&directory, "m1").unwrap(), ["a", "b", "c"]);
    let blob = directory.blob(&stream("m1"), &Hash::of_bytes(b"a blob"));
    assert!(blob.unwrap().is_some());
}

/// Neither for who had already looked at a stream nor for who had not.
#[cfg(unix)]
#[test]
fn sto_1_4_a_storage_that_is_no_longer_there_is_not_an_empty_one() {
    let scratch = Scratch::new();
    let storage = scratch.path().join("storage");
    let elsewhere = scratch.path().join("elsewhere");
    let (directory, _) = open_closed(&storage, SystemDisk);
    written(&directory, "m1", 0, &["a"]);
    written(&directory, "m2", 0, &["a"]);
    drop(directory);
    let (directory, _) = open_closed(&storage, SystemDisk);
    assert_eq!(said(&directory, "m1").unwrap(), ["a"]);
    fs::rename(&storage, &elsewhere).unwrap();
    let refused = Err(StoreFailure::Unavailable);
    for id in ["m1", "m2", "never"] {
        let (stream, blob) = (stream(id), Hash::of_bytes(b"a blob"));
        assert_eq!(read(&directory, id).map(drop), refused, "{id}");
        assert_eq!(
            directory.read(&stream, super::invented::known(1)).map(drop),
            refused
        );
        assert_eq!(directory.blob(&stream, &blob).map(drop), refused, "{id}");
        assert_eq!(
            directory.keep(&stream, Room::Common, b"b").map(drop),
            refused
        );
        assert_eq!(append(&directory, id, 1, &["b"]).map(drop), refused, "{id}");
        assert_eq!(directory.delete(&stream), refused, "{id}");
    }
    fs::rename(&elsewhere, &storage).unwrap();
    for id in ["m1", "m2"] {
        assert_eq!(said(&directory, id).unwrap(), ["a"]);
    }
}

/// Of a stream, of a kind, of what was never whole and of the first level.
#[test]
fn sto_4_13_nothing_strange_prevents_the_start_and_it_tells_which_one() {
    for (strange, is_folder) in [
        (M1, false),
        ("streams/mission/x9", false),
        ("blobs/mission/m1", false),
        ("streams/watch", false),
        ("blobs/watch", false),
        ("streams/mission/m1/.tmp-1", true),
        ("blobs/mission/m1/.tmp-1", true),
    ] {
        let scratch = storage();
        let place = scratch.path().join(strange);
        if is_folder {
            fs::create_dir(&place).unwrap();
        } else {
            if place.is_dir() {
                fs::remove_dir_all(&place).unwrap();
            }
            fs::write(&place, "of somebody").unwrap();
        }
        for _ in ["the first time", "again"] {
            let (directory, closed) = open_closed(scratch.path(), SystemDisk);
            assert_eq!(closed, [damaged(strange)]);
            if strange.starts_with(M1) {
                assert_eq!(append(&directory, "m1", 3, &["d"]), Err(damaged(strange)));
            }
            the_rest_works(&directory);
        }
    }
}

#[test]
fn sto_4_13_a_deletion_that_cannot_be_ended_closes_only_its_stream() {
    let scratch = storage();
    let strange = format!("{M1}/a folder");
    fs::create_dir(scratch.path().join(&strange)).unwrap();
    let (directory, closed) = open_closed(scratch.path(), SystemDisk);
    assert!(closed.is_empty(), "nothing was half done");
    assert_eq!(directory.delete(&stream("m1")), Err(damaged(&strange)));
    assert_eq!(read(&directory, "m1"), Err(damaged(&strange)));
    drop(directory);
    for _ in ["the first time", "again"] {
        let (directory, closed) = open_closed(scratch.path(), SystemDisk);
        assert_eq!(closed, [damaged(&strange)]);
        assert_eq!(read(&directory, "m1"), Err(damaged(&strange)));
        assert_eq!(append(&directory, "m1", 0, &["a"]), Err(damaged(&strange)));
        the_rest_works(&directory);
    }
    // Whoever takes away what is strange can delete it.
    fs::remove_dir(scratch.path().join(&strange)).unwrap();
    let (directory, closed) = open_closed(scratch.path(), SystemDisk);
    assert!(closed.is_empty());
    written(&directory, "m1", 0, &["a"]);
}

/// Some systems say of a folder that it may not be touched, and not that it is one.
#[test]
fn sto_4_13_a_folder_in_the_place_of_a_file_is_damage_whatever_the_system_says_of_it() {
    let scratch = storage();
    let strange = format!("{M1}/a folder");
    fs::create_dir(scratch.path().join(&strange)).unwrap();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::Denied("a folder"));
    let (directory, _) = open_closed(scratch.path(), disk);
    assert_eq!(directory.delete(&stream("m1")), Err(damaged(&strange)));
}

/// Deleting it is one of the two ways of solving it.
#[test]
fn sto_4_13_a_damaged_stream_is_deleted_and_begins_again() {
    let scratch = storage();
    fs::write(scratch.path().join(SECOND), "").unwrap();
    let (directory, _) = open_closed(scratch.path(), SystemDisk);
    assert_eq!(read(&directory, "m1"), Err(damaged(SECOND)));
    assert_eq!(directory.delete(&stream("m1")), Ok(()));
    let answer = append(&directory, "m1", 0, &["a"]).unwrap();
    assert_eq!(answer, Appended::Written(EventNumber::new(1).unwrap()));
}

#[cfg(unix)]
pub(super) fn link(target: &Path, place: &Path) {
    std::os::unix::fs::symlink(target, place).unwrap();
}

/// A junction, which any user can make.
#[cfg(windows)]
pub(super) fn link(target: &Path, place: &Path) {
    // `mklink` takes for an option what follows a `/`.
    let paths = [place, target].map(|path| path.components().collect::<std::path::PathBuf>());
    let mut command = std::process::Command::new("cmd");
    let made = command.args(["/c", "mklink", "/J"]).args(paths).output();
    assert!(made.unwrap().status.success());
}

#[test]
fn sto_1_4_no_link_is_followed_inside_the_storage() {
    for linked in ["streams/mission", "blobs/mission"] {
        for at_start in [true, false] {
            let scratch = storage();
            let folder = scratch.path().join(linked);
            let exchange = || {
                fs::remove_dir_all(folder.join("m1")).unwrap();
                link(&folder.join("m2"), &folder.join("m1"));
            };
            if at_start {
                exchange();
            }
            let (directory, closed) = open_closed(scratch.path(), SystemDisk);
            let path = format!("{linked}/m1");
            if at_start {
                assert_eq!(closed, [damaged(&path)]);
            } else {
                written(&directory, "m1", 3, &["d"]);
                exchange();
            }
            let blob = directory.keep(&stream("m1"), Room::Common, b"never");
            let event = append(&directory, "m1", 4, &["never"]);
            if linked.starts_with("blobs") {
                assert_eq!(blob, Err(damaged(&path)));
            } else {
                assert!(event.is_err());
            }
            assert_eq!(directory.delete(&stream("m1")), Err(damaged(&path)));
            assert_eq!(said(&directory, "m2").unwrap(), ["a"]);
            the_rest_works(&directory);
        }
    }
}

#[test]
fn sto_1_4_the_folder_of_the_storage_may_be_a_link() {
    let scratch = Scratch::new();
    let [place, linked] = ["place", "linked"].map(|name| scratch.path().join(name));
    fs::create_dir(&place).unwrap();
    link(&place, &linked);
    let (directory, _) = open_closed(&linked, SystemDisk);
    written(&directory, "m1", 0, &["a"]);
    assert!(place.join("streams/mission/m1").exists());
}

/// Whoever wrote after it would leave a hole, and whoever read would not know that something is missing.
#[test]
fn sto_4_13_a_last_batch_that_goes_away_while_it_is_remembered_is_missing() {
    let last = "streams/mission/m1/000000000003";
    let next: [Operation; 4] = [
        |directory| {
            directory
                .read(&stream("m1"), super::invented::known(0))
                .map(drop)
        },
        |directory| {
            directory
                .read(&stream("m1"), super::invented::known(3))
                .map(drop)
        },
        |directory| append(directory, "m1", 3, &["d"]).map(drop),
        |directory| {
            let kept = directory.keep(&stream("m1"), Room::Common, b"other");
            kept.map(drop)
        },
    ];
    let removals: [Exchange; 2] = [|place| fs::remove_file(place).unwrap(), folder];
    for (operation, remove) in next
        .iter()
        .flat_map(|one| removals.map(|other| (one, other)))
    {
        let scratch = storage();
        let (directory, _) = open_closed(scratch.path(), SystemDisk);
        assert_eq!(said(&directory, "m1").unwrap(), ["a", "b", "c"]);
        let place = scratch.path().join(last);
        let kept = fs::read(&place).unwrap();
        remove(&place);
        assert_eq!(operation(&directory), Err(damaged(last)));
        assert!(
            !scratch
                .path()
                .join("streams/mission/m1/000000000004")
                .exists()
        );
        // It is remembered, although it comes back.
        if place.is_dir() {
            fs::remove_dir(&place).unwrap();
        }
        fs::write(&place, kept).unwrap();
        assert_eq!(read(&directory, "m1"), Err(damaged(last)));
        the_rest_works(&directory);
    }
}

/// That it cannot be looked at says nothing of whether it is there.
#[test]
fn sto_4_13_a_last_batch_that_the_disk_refuses_to_look_at_is_not_missing() {
    let scratch = storage();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
    let (directory, _) = open_closed(scratch.path(), disk.clone());
    assert_eq!(said(&directory, "m1").unwrap().len(), 3);
    // The first look is at the storage.
    disk.put(Fault::BlindOnce(1));
    let last = "streams/mission/m1/000000000003";
    assert_eq!(append(&directory, "m1", 3, &["d"]), Err(refused(last)));
    written(&directory, "m1", 3, &["d"]);
}
