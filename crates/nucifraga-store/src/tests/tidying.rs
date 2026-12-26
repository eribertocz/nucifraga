//! What was left half done in a stream is ended once the storage is ready, and whoever uses the stream first never sees it
//! (STO-1.4, STO-4.13).

use std::cell::Cell;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::thread;

use nucifraga_ports::{Appended, EventNumber, Room, StoreFailure};

use super::forgetful::{Fault, ForgetfulDisk, Left};
use super::invented::{
    Chance, Scratch, Stored, append, clock, open, paths, said, started, stream, tidied, written,
};
#[cfg(unix)]
use super::while_used::Meanwhile;
#[cfg(unix)]
use crate::CannotWrite;
use crate::layout::path;
use crate::{Directory, Disk, OpenFailure, SystemDisk};

fn ready(path: &Path) -> Directory {
    let opened = started(path, SystemDisk, Chance, clock()).unwrap();
    assert_eq!(opened.closed, []);
    opened.directory
}

/// Of `m1`, half a batch and half a blob; `m2` was being deleted; of `m3` only its folders are left; `m4` is whole.
fn left_half_done() -> Scratch {
    let scratch = Scratch::new();
    let directory = open(scratch.path()).unwrap();
    for id in ["m1", "m2", "m4"] {
        written(&directory, id, 0, &["a"]);
        Stored::keep(&directory, &stream(id), Room::Common, b"a").unwrap();
    }
    drop(directory);
    let at = |inside: &str| scratch.path().join(inside);
    fs::write(at("streams/mission/m1/.tmp-00"), "half").unwrap();
    fs::write(at("blobs/mission/m1/.tmp-00"), "half").unwrap();
    fs::write(at("streams/mission/m2/gone"), "").unwrap();
    fs::create_dir(at("streams/mission/m3")).unwrap();
    fs::create_dir(at("blobs/mission/m3")).unwrap();
    scratch
}

fn is_there(scratch: &Scratch, inside: &str) -> bool {
    scratch.path().join(inside).exists()
}

#[test]
fn sto_4_13_what_was_left_half_done_in_a_stream_is_ended_after_the_start() {
    let scratch = left_half_done();
    let before = paths(scratch.path());
    let directory = ready(scratch.path());
    assert_eq!(paths(scratch.path()), before, "the start does not touch it");
    assert_eq!(tidied(&directory), []);
    let left = paths(scratch.path());
    let is_half_done = |path: &String| path.contains(".tmp-") || path.contains("/m2");
    let whole: Vec<String> = before
        .into_iter()
        .filter(|path| !is_half_done(path))
        .collect();
    assert_eq!(left, whole);
    for folder in [
        "streams/mission/m2",
        "streams/mission/m3",
        "blobs/mission/m3",
    ] {
        assert!(!is_there(&scratch, folder), "{folder}");
    }
    for (id, says) in [("m1", &["a"][..]), ("m2", &[]), ("m3", &[]), ("m4", &["a"])] {
        assert_eq!(said(&directory, id).unwrap(), says, "{id}");
    }
}

/// Before anybody has ended it, and what is written then stays.
#[test]
fn sto_4_13_whoever_uses_a_stream_first_never_sees_what_was_half_done() {
    let scratch = left_half_done();
    let directory = ready(scratch.path());
    for (id, says) in [("m1", &["a"][..]), ("m2", &[]), ("m3", &[])] {
        assert_eq!(said(&directory, id).unwrap(), says, "{id}");
        let last = i64::try_from(says.len()).unwrap();
        written(&directory, id, last, &["b"]);
        Stored::keep(&directory, &stream(id), Room::Common, b"b").unwrap();
    }
    let blobs = |id: &str| paths(&scratch.path().join("blobs/mission").join(id)).len();
    assert_eq!(blobs("m2"), 1, "those of before went with it");
    assert_eq!(tidied(&directory), []);
    assert_eq!(said(&directory, "m1").unwrap(), ["a", "b"]);
    assert_eq!(said(&directory, "m2").unwrap(), ["b"]);
    assert_eq!(said(&directory, "m3").unwrap(), ["b"]);
    assert_eq!([blobs("m1"), blobs("m2"), blobs("m3")], [2, 1, 1]);
}

#[test]
fn sto_4_13_what_cannot_be_ended_is_told_once_and_closes_only_its_stream() {
    let scratch = left_half_done();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
    let opened = started(scratch.path(), disk.clone(), Chance, clock()).unwrap();
    disk.put(Fault::Denied("m1"));
    let directory = opened.directory;
    let refused = |inside| StoreFailure::Refused(path(inside));
    let told = tidied(&directory);
    assert_eq!(
        told,
        [refused("blobs/mission/m1"), refused("streams/mission/m1")]
    );
    assert!(said(&directory, "m1").is_err());
    assert_eq!(said(&directory, "m2").unwrap(), [""; 0]);
    assert_eq!(said(&directory, "m4").unwrap(), ["a"]);
    disk.put(Fault::None);
    assert_eq!(said(&directory, "m1").unwrap(), ["a"]);
    assert_eq!(tidied(&directory), []);
}

#[test]
fn sto_4_13_it_ends_when_the_service_does() {
    let scratch = left_half_done();
    let directory = ready(scratch.path());
    let before = paths(scratch.path());
    directory.end_half_done(&|| true, &mut |told| panic!("{told:?}"));
    assert_eq!(paths(scratch.path()), before);
    // After some of them.
    let asked = Cell::new(0);
    let is_ending = || {
        asked.set(asked.get() + 1);
        asked.get() > 1
    };
    directory.end_half_done(&is_ending, &mut |told| panic!("{told:?}"));
    assert_eq!(asked.get(), 2);
    assert!(is_there(&scratch, "streams/mission/m1/.tmp-00"));
}

/// It would be a line of the log for each stream.
#[test]
fn sto_4_13_a_disk_that_refuses_everything_is_told_once() {
    let scratch = left_half_done();
    for calls in 0..3 {
        let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
        let opened = started(scratch.path(), disk.clone(), Chance, clock()).unwrap();
        disk.put(Fault::Cut(calls));
        assert_eq!(tidied(&opened.directory), [StoreFailure::Unavailable]);
    }
}

#[test]
fn sto_4_13_who_writes_meanwhile_loses_nothing() {
    let scratch = Scratch::new();
    let directory = open(scratch.path()).unwrap();
    let ids: Vec<String> = (0..20).map(|id| format!("m{id}")).collect();
    thread::scope(|scope| {
        let writing = scope.spawn(|| {
            for after in 0..5 {
                for id in &ids {
                    append(&directory, id, after, &["a"]).unwrap();
                    Stored::keep(&directory, &stream(id), Room::Common, b"a").unwrap();
                }
            }
        });
        while !writing.is_finished() {
            assert_eq!(tidied(&directory), []);
        }
    });
    for id in &ids {
        assert_eq!(said(&directory, id).unwrap(), ["a"; 5]);
    }
}

/// Of a restore that never was complete, and of a deletion that was cut.
fn left_in_the_first_level() -> Scratch {
    let scratch = Scratch::new();
    drop(open(scratch.path()).unwrap());
    for folder in ["restoring/streams", ".tmp-00/keys"] {
        let folder = scratch.path().join(folder);
        fs::create_dir_all(&folder).unwrap();
        for number in 0..5 {
            fs::write(folder.join(number.to_string()), "half").unwrap();
        }
    }
    fs::write(scratch.path().join("keys/_/.tmp-00"), "of a key").unwrap();
    scratch
}

fn unfinished(scratch: &Scratch) -> usize {
    let names = fs::read_dir(scratch.path()).unwrap();
    let names = names.map(|entry| entry.unwrap().file_name().into_string().unwrap());
    names.filter(|name| name.starts_with(".tmp-")).count()
}

#[test]
fn sto_4_13_the_start_only_gives_another_name_to_what_a_restore_left_unfinished() {
    let scratch = left_in_the_first_level();
    let directory = ready(scratch.path());
    assert!(!is_there(&scratch, "restoring"));
    assert_eq!(unfinished(&scratch), 2);
    let half = paths(scratch.path());
    let half = half.iter().filter(|path| path.starts_with(".tmp-"));
    assert_eq!(half.count(), 10, "nothing of it has been deleted yet");
    assert!(
        !is_there(&scratch, "keys/_/.tmp-00"),
        "it may be a destroyed key"
    );
    assert_eq!(tidied(&directory), []);
    assert_eq!(unfinished(&scratch), 0);
}

/// Whoever looks at whether the storage can be written makes one there at any moment.
#[test]
fn sto_4_13_what_is_begun_once_it_is_ready_is_not_touched() {
    let scratch = left_in_the_first_level();
    let directory = ready(scratch.path());
    fs::write(scratch.path().join(".tmp-new"), "in course").unwrap();
    assert_eq!(tidied(&directory), []);
    assert_eq!(unfinished(&scratch), 1);
    assert!(is_there(&scratch, ".tmp-new"));
}

/// In the middle of a folder too. The next start goes on.
#[test]
fn sto_4_13_what_takes_long_to_delete_does_not_hold_the_end_of_the_service() {
    let scratch = left_in_the_first_level();
    let directory = ready(scratch.path());
    let asked = Cell::new(0);
    let is_ending = || {
        asked.set(asked.get() + 1);
        asked.get() > 4
    };
    directory.end_half_done(&is_ending, &mut |told| panic!("{told:?}"));
    assert_eq!(asked.get(), 5);
    let left = |scratch: &Scratch| {
        let paths = paths(scratch.path());
        paths
            .iter()
            .filter(|path| path.starts_with(".tmp-"))
            .count()
    };
    assert!((1..10).contains(&left(&scratch)));
    drop(directory);
    drop(open(scratch.path()).unwrap());
    assert_eq!(unfinished(&scratch), 0);
}

#[test]
fn sto_4_13_what_does_not_go_in_the_first_level_is_told_and_the_rest_goes() {
    let scratch = left_in_the_first_level();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
    let opened = started(scratch.path(), disk.clone(), Chance, clock()).unwrap();
    disk.put(Fault::Denied(".tmp-00"));
    let told = tidied(&opened.directory);
    assert_eq!(told, [StoreFailure::Refused(path(".tmp-00"))]);
    disk.put(Fault::None);
    let left = super::invented::paths_on(&disk, scratch.path());
    let left: Vec<_> = left
        .iter()
        .filter(|path| path.starts_with(".tmp-"))
        .collect();
    assert!(
        left.iter().all(|path| path.starts_with(".tmp-00/")),
        "{left:?}"
    );
}

/// What was refused while reading stays refused, whatever else the disk refuses of the same stream meanwhile.
#[test]
fn sto_4_13_a_tidying_that_is_refused_does_not_hide_a_read_that_was() {
    let scratch = Scratch::new();
    let directory = open(scratch.path()).unwrap();
    written(&directory, "m1", 0, &["a"]);
    written(&directory, "m1", 1, &["b"]);
    drop(directory);
    let unfinished = "streams/mission/m1/.tmp-00";
    fs::write(scratch.path().join(unfinished), "half").unwrap();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
    let opened = started(scratch.path(), disk.clone(), Chance, clock()).unwrap();
    let directory = opened.directory;
    let first = Fault::Unreadable("000000000001");
    disk.put(first);
    let refused = StoreFailure::Refused(path("streams/mission/m1/000000000001"));
    assert_eq!(said(&directory, "m1"), Err(refused.clone()));
    assert_eq!(append(&directory, "m1", 2, &["c"]), Err(refused.clone()));
    disk.put(Fault::Unreadable(".tmp-00"));
    let untidy = StoreFailure::Refused(path(unfinished));
    assert_eq!(tidied(&directory), std::slice::from_ref(&untidy));
    disk.put(first);
    assert_eq!(append(&directory, "m1", 2, &["c"]), Err(refused));
    // And the other way round.
    disk.put(Fault::Unreadable(".tmp-00"));
    assert_eq!(
        append(&directory, "m1", 2, &["c"]),
        Ok(Appended::Written(EventNumber::new(3).unwrap()))
    );
}

/// Without a reserve to give back, and on a disk that has no more files: what was left is what gives the room.
#[test]
fn sto_4_13_a_start_without_room_deletes_first_what_was_unfinished() {
    for (is_new, places) in [(false, 0), (false, 1), (true, 0), (true, 1), (true, 2)] {
        let scratch = Scratch::new();
        if !is_new {
            drop(open(scratch.path()).unwrap());
            fs::remove_dir_all(scratch.path().join("reserve")).unwrap();
        }
        for folder in ["restoring/streams", ".tmp-00/keys"] {
            let folder = scratch.path().join(folder);
            fs::create_dir_all(&folder).unwrap();
            for number in 0..50 {
                fs::write(folder.join(number.to_string()), "half").unwrap();
            }
        }
        let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
        disk.leave_places(places);
        let opened = started(scratch.path(), disk.clone(), Chance, clock());
        let opened = opened.unwrap_or_else(|failure| panic!("{is_new}, {places}: {failure:?}"));
        assert_eq!(opened.closed, []);
        assert_eq!(tidied(&opened.directory), []);
        drop(opened);
        // Now there is room for the reserve, without which nothing common is written.
        let opened = started(scratch.path(), disk, Chance, clock()).unwrap();
        written(&opened.directory, "m1", 0, &["a"]);
    }
}

/// Files and not folders, whose own places would be enough. Some systems give back the room only once the folder is flushed.
#[test]
fn sto_4_13_the_room_of_what_is_deleted_in_the_first_level_is_given_back() {
    for places in [0, 1] {
        let scratch = Scratch::new();
        drop(open(scratch.path()).unwrap());
        fs::remove_dir_all(scratch.path().join("reserve")).unwrap();
        for number in 0..30 {
            fs::write(scratch.path().join(format!(".tmp-{number}")), "half").unwrap();
        }
        let disk = ForgetfulDisk::over(scratch.path(), Fault::Unreadable(".tmp-7"));
        disk.leave_places(places);
        let opened = started(scratch.path(), disk.clone(), Chance, clock()).unwrap();
        // What does not go is told, by the start or after it.
        let told = [opened.closed, tidied(&opened.directory)].concat();
        assert_eq!(told, [StoreFailure::Refused(path(".tmp-7"))], "{places}");
        // The reserve takes seven of the 29, once there are.
        assert!(
            disk.places_left() >= Some(20),
            "{places}: {:?}",
            disk.places_left()
        );
    }
}

/// The first try may have written everything, and only its confirmation was refused: it is ours, and not of somebody else.
#[test]
fn sto_4_13_a_beginning_that_fails_once_is_never_taken_for_damage() {
    let mut started_again = 0;
    for calls in 0.. {
        let scratch = Scratch::new();
        fs::create_dir_all(scratch.path().join(".tmp-00/keys")).unwrap();
        let disk = ForgetfulDisk::over(scratch.path(), Fault::Once(calls, ErrorKind::Other));
        let opened = started(scratch.path(), disk.clone(), Chance, clock());
        let has_failed = disk.failed();
        disk.put(Fault::None);
        match opened {
            Ok(opened) => {
                started_again = usize::from(has_failed).saturating_add(started_again);
                assert_eq!(tidied(&opened.directory), [], "{calls} calls");
            }
            Err(failure) => assert_eq!(failure, OpenFailure::Unavailable, "{calls} calls"),
        }
        let opened = started(scratch.path(), disk, Chance, clock()).unwrap();
        written(&opened.directory, "m1", 0, &["a"]);
        if !has_failed {
            break;
        }
    }
    assert!(started_again > 10, "{started_again}");
}

/// What the disk refuses there is not of somebody else, and it is said which one it is.
#[test]
fn sto_4_13_a_new_storage_that_cannot_take_away_an_unfinished_restore_says_so() {
    let mut refused = 0;
    for calls in 0.. {
        let scratch = Scratch::new();
        fs::create_dir_all(scratch.path().join("restoring/streams")).unwrap();
        let disk = ForgetfulDisk::over(scratch.path(), Fault::Once(calls, ErrorKind::Other));
        let opened = started(scratch.path(), disk.clone(), Chance, clock()).map(drop);
        let has_failed = disk.failed();
        disk.put(Fault::None);
        match opened {
            Ok(()) => {}
            Err(OpenFailure::Restoring(folder)) => {
                assert_eq!(folder, path("restoring"));
                refused += 1;
            }
            Err(failure) => assert_eq!(failure, OpenFailure::Unavailable, "{calls} calls"),
        }
        assert!(started(scratch.path(), disk, Chance, clock()).is_ok());
        if !has_failed {
            break;
        }
    }
    // Its flush, and its other name.
    assert_eq!(refused, 2);
}

/// A pipe would be waited for without an end, and what a link leads to is of somebody else.
#[cfg(unix)]
#[test]
fn sto_4_13_what_is_no_folder_in_the_place_of_a_restore_is_never_opened() {
    use std::os::unix::fs::symlink;
    use std::process::Command;
    use std::sync::mpsc::channel;
    use std::time::Duration;
    let pipe = |place: &Path, _: &Path| {
        assert!(
            Command::new("mkfifo")
                .arg(place)
                .status()
                .unwrap()
                .success()
        );
    };
    let link = |place: &Path, other: &Path| symlink(other, place).unwrap();
    let file = |place: &Path, _: &Path| fs::write(place, "of somebody").unwrap();
    for is_new in [true, false] {
        for make in [pipe as fn(&Path, &Path), link, file] {
            let [scratch, other] = [Scratch::new(), Scratch::new()];
            fs::write(other.path().join("a"), "of somebody").unwrap();
            // Not even what says that a restore is complete is believed there.
            fs::write(other.path().join("complete"), "of somebody").unwrap();
            if !is_new {
                drop(open(scratch.path()).unwrap());
            }
            make(&scratch.path().join("restoring"), other.path());
            let (tell, told) = channel();
            let place = scratch.path().to_owned();
            std::thread::spawn(move || {
                let opened = started(&place, SystemDisk, Chance, clock()).unwrap();
                tell.send((opened.closed, tidied(&opened.directory)))
            });
            let told = told.recv_timeout(Duration::from_secs(20));
            assert_eq!(told, Ok((vec![], vec![])));
            assert_eq!(unfinished(&scratch), 0);
            assert!(!is_there(&scratch, "restoring") && is_there(&other, "a"));
        }
    }
}

/// What the disk refuses once while a storage begins is tried again, when what was unfinished has gone.
#[test]
fn sto_4_13_a_beginning_tries_again_what_was_refused_in_one_file() {
    let name = "keys/_/names";
    let mut tried_again = 0;
    for calls in 0.. {
        let scratch = Scratch::new();
        for folder in [".tmp-00", "keys/_"] {
            fs::create_dir_all(scratch.path().join(folder)).unwrap();
        }
        fs::write(scratch.path().join(name), "of a beginning that was cut").unwrap();
        let disk = ForgetfulDisk::over(scratch.path(), Fault::Once(calls, ErrorKind::Other));
        let opened = started(scratch.path(), disk.clone(), Chance, clock());
        let Some(refused) = disk.refused() else {
            break;
        };
        if refused == scratch.path().join(name) {
            assert!(opened.is_ok(), "{calls} calls");
            tried_again += 1;
        }
    }
    assert!(tried_again > 0);
}

/// Some disks need room for a new name.
#[test]
fn sto_4_13_what_has_no_room_for_another_name_is_deleted_where_it_is() {
    for calls in 0.. {
        let scratch = left_in_the_first_level();
        let once = Fault::Once(calls, ErrorKind::StorageFull);
        let disk = ForgetfulDisk::over(scratch.path(), once);
        let opened = started(scratch.path(), disk.clone(), Chance, clock());
        let has_failed = disk.failed();
        disk.put(Fault::None);
        match opened {
            Ok(opened) => {
                assert_eq!(opened.closed, [], "{calls} calls");
                assert!(disk.look(&scratch.path().join("restoring")).is_err());
            }
            // The folder above, and that `complete` is gone, have to be certain before anything else.
            Err(failure) => assert!(calls < 2, "{calls} calls: {failure:?}"),
        }
        if !has_failed {
            break;
        }
    }
}

/// That `complete` is gone is certain by then, so whatever else is refused of what is left is only told.
#[test]
fn sto_4_11_what_is_refused_while_it_is_set_aside_is_told_and_the_start_goes_on() {
    let mut told = 0;
    for calls in 2.. {
        let scratch = left_in_the_first_level();
        let disk = ForgetfulDisk::over(scratch.path(), Fault::Once(calls, ErrorKind::Other));
        let opened = started(scratch.path(), disk.clone(), Chance, clock());
        let refused = disk.refused();
        disk.put(Fault::None);
        // What comes after it is what the start writes.
        let is_of_it = refused
            .is_some_and(|path| path == scratch.path().join("restoring") || path == scratch.path());
        if !is_of_it {
            break;
        }
        told += 1;
        let opened = opened.unwrap_or_else(|failure| panic!("{calls} calls: {failure:?}"));
        assert_eq!(
            opened.closed,
            [StoreFailure::Refused(path("restoring"))],
            "{calls}"
        );
        written(&opened.directory, "m1", 0, &["a"]);
    }
    // The name and its flush.
    assert_eq!(told, 2);
}

/// Otherwise a cut would bring it back, and some systems would not give back its room.
#[test]
fn sto_4_13_what_was_deleted_in_the_first_level_is_gone_after_a_cut() {
    let scratch = left_in_the_first_level();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
    let opened = started(scratch.path(), disk.clone(), Chance, clock()).unwrap();
    assert_eq!(tidied(&opened.directory), []);
    drop(opened);
    let names = disk
        .after_a_cut(Left::Nothing)
        .names(scratch.path())
        .unwrap();
    let is_unfinished = |name: &std::ffi::OsString| name.to_string_lossy().starts_with(".tmp-");
    assert!(!names.iter().any(is_unfinished), "{names:?}");
}

/// Whoever asks whether it can be written is told so, and with another text. Windows does not let the folder go.
#[cfg(unix)]
#[test]
fn sto_1_9_in_the_place_of_a_storage_that_was_moved_nothing_is_ended_nor_told() {
    for puts_another in [false, true] {
        let ours = left_half_done();
        fs::create_dir(ours.path().join(".tmp-00")).unwrap();
        let directory = ready(ours.path());
        let elsewhere = ours.path().with_extension("moved");
        fs::rename(ours.path(), &elsewhere).unwrap();
        let another = left_half_done();
        if puts_another {
            fs::rename(another.path(), ours.path()).unwrap();
        }
        let before = [ours.path(), &elsewhere].map(|folder| folder.exists().then(|| paths(folder)));
        assert_eq!(tidied(&directory), [], "{puts_another}");
        let after = [ours.path(), &elsewhere].map(|folder| folder.exists().then(|| paths(folder)));
        assert_eq!(after, before);
        assert_eq!(directory.try_writing(), Err(CannotWrite::LockLost));
        // Each one takes its own away.
        drop(directory);
        if puts_another {
            fs::rename(ours.path(), another.path()).unwrap();
        }
        fs::rename(elsewhere, ours.path()).unwrap();
    }
}

/// In the middle of a stream too, where in the other storage it is alive. The one file is the instant between looking and
/// deleting, as in any write.
#[cfg(unix)]
#[test]
fn sto_1_9_a_deletion_ends_when_the_storage_is_moved_in_the_middle_of_it() {
    const BLOBS: u8 = 6;
    let mut tried = 0;
    for calls in 0.. {
        let [ours, another] = [(); 2].map(|()| {
            let scratch = Scratch::new();
            let directory = open(scratch.path()).unwrap();
            written(&directory, "m1", 0, &["a"]);
            for blob in 0..BLOBS {
                Stored::keep(&directory, &stream("m1"), Room::Common, &[blob]).unwrap();
            }
            scratch
        });
        fs::write(ours.path().join("streams/mission/m1/gone"), "").unwrap();
        let alive = paths(another.path());
        let elsewhere = ours.path().with_extension("moved");
        let [from, to, other] = [ours.path(), &elsewhere, another.path()].map(Path::to_owned);
        let swap = Box::new(move || {
            fs::rename(&from, &to).unwrap();
            fs::rename(&other, &from).unwrap();
        });
        let disk = Meanwhile::new(SystemDisk, calls, swap);
        let opened = started(ours.path(), disk.clone(), Chance, clock());
        // What is tried is what comes once it is ready.
        if !disk.has_acted() {
            assert_eq!(tidied(&opened.unwrap().directory), [], "{calls} calls");
            if !disk.has_acted() {
                break;
            }
            tried += 1;
        } else {
            drop(opened);
            fs::rename(ours.path(), another.path()).unwrap();
            fs::rename(elsewhere, ours.path()).unwrap();
            continue;
        }
        let left = paths(ours.path());
        let lost = alive.iter().filter(|path| !left.contains(path)).count();
        assert!(lost <= 1, "{calls} calls: {lost}");
        fs::rename(ours.path(), another.path()).unwrap();
        fs::rename(elsewhere, ours.path()).unwrap();
    }
    assert!(tried > 20, "{tried}");
}
