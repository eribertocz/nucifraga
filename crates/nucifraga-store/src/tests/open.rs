//! How it begins (STO-1.4, STO-4.6, FMT-3.6, and "On its first start" of the plan).

use std::fs;
use std::io::ErrorKind;
use std::sync::atomic::AtomicU64;

use super::forgetful::{Fault, ForgetfulDisk};
use super::invented::{
    Chance, ChanceFor, Scratch, Stored, clock, open, open_on, open_with, opened, paths, paths_on,
    said, written,
};
use crate::layout;
use crate::{Disk, OpenFailure, Opened, SystemDisk};

const FIRST: [&str; 11] = [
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
];

#[test]
fn fmt_3_6_format_has_its_twelve_bytes() {
    let scratch = Scratch::new();
    drop(open(scratch.path()).unwrap());
    let format = fs::read(scratch.path().join("format")).unwrap();
    assert_eq!(format, b"nucifraga 1\n");
    assert_eq!(format.len(), 12);
}

#[test]
fn fmt_3_6_another_content_is_damage() {
    for content in [
        "",
        "nucifraga 1",
        "nucifraga 01\n",
        "nucifraga 0\n",
        "nucifraga x\n",
        "1\n",
    ] {
        let scratch = Scratch::new();
        fs::write(scratch.path().join("format"), content).unwrap();
        let damaged = OpenFailure::Damaged(layout::path("format"));
        assert_eq!(open(scratch.path()).map(drop), Err(damaged), "{content:?}");
    }
}

#[test]
fn sto_4_6_a_state_of_a_later_layout_is_refused_and_nothing_is_written() {
    let scratch = Scratch::new();
    fs::write(scratch.path().join("format"), "nucifraga 2\n").unwrap();
    fs::write(scratch.path().join(".tmp-00"), "of the later one").unwrap();
    assert_eq!(open(scratch.path()).map(drop), Err(OpenFailure::Newer));
    assert_eq!(paths(scratch.path()), [".tmp-00", "format"]);
}

#[test]
fn sto_1_4_a_folder_that_does_not_exist_is_made_if_the_one_above_does() {
    let scratch = Scratch::new();
    let storage = scratch.path().join("storage");
    drop(open(&storage).unwrap());
    assert_eq!(paths(&storage), FIRST);
    let unavailable = Err(OpenFailure::Unavailable);
    assert_eq!(
        open(&scratch.path().join("not/there")).map(drop),
        unavailable
    );
    assert_eq!(open(&storage.join("format")).map(drop), unavailable);
}

#[cfg(unix)]
#[test]
fn sto_1_4_on_linux_and_macos_only_its_owner_reads_the_storage() {
    use std::os::unix::fs::PermissionsExt;
    let scratch = Scratch::new();
    let storage = scratch.path().join("storage");
    written(&open(&storage).unwrap(), "m1", 0, &["a"]);
    let mode = |path: &str| {
        let permissions = fs::metadata(storage.join(path)).unwrap().permissions();
        permissions.mode() & 0o777
    };
    for folder in ["", "streams", "streams/mission", "streams/mission/m1"] {
        assert_eq!(mode(folder), 0o700, "{folder}");
    }
    for file in paths(&storage) {
        assert_eq!(mode(&file), 0o600, "{file}");
    }
}

#[test]
fn sto_1_4_a_file_system_without_hard_links_is_refused_at_the_start() {
    let scratch = Scratch::new();
    let disk = |fault| ForgetfulDisk::over(scratch.path(), fault);
    let refused = Err(OpenFailure::Unavailable);
    assert_eq!(
        open_on(scratch.path(), disk(Fault::NoLinks)).map(drop),
        refused
    );
    // Also one that was moved there after it began.
    drop(open(scratch.path()).unwrap());
    assert_eq!(
        open_on(scratch.path(), disk(Fault::NoLinks)).map(drop),
        refused
    );
}

#[test]
fn sto_1_4_what_was_never_whole_is_ignored_and_deleted_at_the_next_start() {
    let scratch = Scratch::new();
    let directory = open(scratch.path()).unwrap();
    written(&directory, "m1", 0, &["a"]);
    directory
        .keep(
            &super::invented::stream("m1"),
            nucifraga_ports::Room::Common,
            b"a",
        )
        .unwrap();
    let blobs = "blobs/mission/m1";
    let whole = paths(scratch.path());
    for folder in ["", "streams/mission/m1", blobs] {
        fs::write(scratch.path().join(folder).join(".tmp-00"), "half").unwrap();
    }
    assert_eq!(said(&directory, "m1").unwrap(), ["a"]);
    drop(directory);
    drop(open(scratch.path()).unwrap());
    assert_eq!(paths(scratch.path()), whole);
}

/// Without `format` nothing was ever confirmed, so what was half done is written again.
#[test]
fn fmt_3_6_a_beginning_that_was_cut_begins_again() {
    let scratch = Scratch::new();
    fs::write(scratch.path().join("installation"), "half").unwrap();
    fs::create_dir(scratch.path().join("lost+found")).unwrap();
    drop(open(scratch.path()).unwrap());
    let installation = fs::read(scratch.path().join("installation")).unwrap();
    let identifier = crate::summed::content(&installation).unwrap();
    assert_eq!(identifier.len(), 37);
    drop(open(scratch.path()).unwrap());
    let again = fs::read(scratch.path().join("installation")).unwrap();
    assert_eq!(again, installation, "it never changes");
}

#[test]
fn fmt_3_6_without_format_and_with_anything_else_it_is_damaged() {
    let scratch = Scratch::new();
    fs::write(scratch.path().join("a letter"), "of somebody").unwrap();
    let damaged = OpenFailure::Damaged(layout::path("format"));
    assert_eq!(open(scratch.path()).map(drop), Err(damaged));
    let letter = fs::read(scratch.path().join("a letter")).unwrap();
    assert_eq!(letter, b"of somebody");
}

/// What it could not read it does not take for something that is not there: it does not open, or it says what stays closed.
#[test]
fn eng_1_4_a_storage_that_is_not_read_does_not_begin_again() {
    let scratch = Scratch::new();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
    let open = || open_on(scratch.path(), disk.clone()).unwrap();
    written(&open(), "m1", 0, &["a"]);
    for looks in 0.. {
        disk.put(Fault::BlindOnce(looks));
        let opened = opened(scratch.path(), disk.clone(), Chance, clock());
        if let Ok(Opened { directory, closed }) = opened {
            let found = said(&directory, "m1");
            let is_wrong = found.is_ok_and(|found| found != ["a"]);
            assert!(!closed.is_empty() || !is_wrong, "{looks} looks");
        }
        let has_failed = disk.failed();
        disk.put(Fault::None);
        assert_eq!(said(&open(), "m1").unwrap(), ["a"]);
        if !has_failed {
            return;
        }
    }
}

#[test]
fn eng_1_4_the_disk_says_what_the_system_refuses() {
    let scratch = Scratch::new();
    let [there, missing] = ["there", "not/there"].map(|name| scratch.path().join(name));
    fs::write(&there, "a").unwrap();
    let disk = SystemDisk;
    let refused = [
        disk.create(&missing, b"a").map(drop),
        disk.link(&there, &missing),
        disk.remove(&missing),
        disk.make_folder(&missing),
        disk.remove_folder(&missing),
        disk.flush_folder(&missing),
        disk.names(&missing).map(drop),
        disk.read(&missing).map(drop),
        disk.look(&missing).map(drop),
        disk.replace(&there, &missing),
        disk.flush_file(&missing),
        disk.target(&missing).map(drop),
    ];
    for answer in refused {
        assert_eq!(answer.unwrap_err().kind(), ErrorKind::NotFound);
    }
    let taken = disk.create(&there, b"b").map(drop).unwrap_err();
    assert_eq!(taken.kind(), ErrorKind::AlreadyExists);
}

/// Of a folder, because on Windows not every user may make one that leads to a file.
#[test]
fn fmt_5_4_the_disk_says_where_a_link_leads() {
    let scratch = Scratch::new();
    let [folder, linked, file] = ["folder", "linked", "file"].map(|name| scratch.path().join(name));
    fs::create_dir(&folder).unwrap();
    fs::write(&file, "a").unwrap();
    super::closed::link(&folder, &linked);
    let target = SystemDisk.target(&linked).unwrap().unwrap();
    assert!(target.ends_with("folder"), "{target:?}");
    for other in [folder, file] {
        assert_eq!(SystemDisk.target(&other).unwrap(), None);
    }
}

#[test]
fn eng_1_4_without_random_bytes_it_does_not_open_and_leaves_nothing_half_done() {
    for times in 0.. {
        let scratch = Scratch::new();
        let randomness = ChanceFor(AtomicU64::new(times));
        let opened = open_with(scratch.path(), SystemDisk, randomness).map(drop);
        let left = paths(scratch.path());
        assert!(!left.iter().any(|path| path.contains(".tmp-")), "{left:?}");
        if opened.is_ok() {
            assert_eq!(left, FIRST);
            return;
        }
        assert_eq!(opened, Err(OpenFailure::Unavailable), "{times} times");
        assert!(!left.iter().any(|path| path.starts_with("reserve")));
    }
}

#[test]
fn sto_4_6_a_later_version_that_writes_before_the_lock_is_noticed_after_it() {
    let scratch = Scratch::new();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::NewerAtLock);
    let refused = open_on(scratch.path(), disk.clone()).map(drop);
    assert_eq!(refused, Err(OpenFailure::Newer));
    disk.put(Fault::None);
    assert_eq!(paths_on(&disk, scratch.path()), ["format"]);
    // The lock is of the true system.
    assert_eq!(paths(scratch.path()), ["lock"]);
}

#[test]
fn fmt_3_9_an_installation_that_is_missing_or_damaged_ends_the_start() {
    let scratch = Scratch::new();
    drop(open(scratch.path()).unwrap());
    let place = scratch.path().join("installation");
    let whole = fs::read(&place).unwrap();
    let damaged = || OpenFailure::Damaged(layout::path("installation"));
    for at in 0..whole.len() {
        let mut changed = whole.clone();
        changed[at] ^= 1;
        fs::write(&place, changed).unwrap();
        assert_eq!(open(scratch.path()).map(drop), Err(damaged()), "{at}");
    }
    fs::remove_file(&place).unwrap();
    assert_eq!(open(scratch.path()).map(drop), Err(damaged()));
    fs::write(&place, whole).unwrap();
    assert_eq!(open(scratch.path()).map(drop), Ok(()));
}

/// Without it, a cut would take away the storage with all that it confirmed.
#[test]
fn sto_1_4_the_folder_is_made_only_where_the_one_above_can_be_flushed() {
    let scratch = Scratch::new();
    let above = scratch.path().join("above");
    fs::create_dir(&above).unwrap();
    let storage = above.join("storage");
    let denied = || ForgetfulDisk::over(scratch.path(), Fault::Denied("above"));
    let refused = Err(OpenFailure::Unavailable);
    for _ in ["the first time", "again"] {
        let disk = denied();
        assert_eq!(open_on(&storage, disk.clone()).map(drop), refused);
        assert!(disk.look(&storage).is_err());
    }
    // Somebody else made it, and only they may write above.
    fs::create_dir(&storage).unwrap();
    assert_eq!(open_on(&storage, denied()).map(drop), Ok(()));
    // Any other failure is of the disk.
    let failing = ForgetfulDisk::over(scratch.path(), Fault::Once(0, ErrorKind::Other));
    assert_eq!(open_on(&storage, failing).map(drop), refused);
}

#[test]
fn sto_1_4_a_start_that_is_refused_leaves_nothing_behind() {
    let scratch = Scratch::new();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::NoLinks);
    assert!(open_on(scratch.path(), disk.clone()).is_err());
    assert_eq!(paths_on(&disk, scratch.path()), ["lock"]);
}

/// The empty folder that a cut leaves at the end of a deletion still has the name of the stream.
#[test]
fn fmt_3_4_the_start_takes_away_the_empty_folder_of_a_deleted_stream() {
    let scratch = Scratch::new();
    drop(open(scratch.path()).unwrap());
    for folder in ["streams/mission/m1", "blobs/mission/m1"] {
        fs::create_dir_all(scratch.path().join(folder)).unwrap();
    }
    drop(open(scratch.path()).unwrap());
    for folder in ["streams/mission/m1", "blobs/mission/m1"] {
        assert!(!scratch.path().join(folder).exists());
    }
}
