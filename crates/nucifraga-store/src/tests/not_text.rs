//! A name that is not text is there like any other: it is seen, told and taken away (STO-4.1, STO-4.2, STO-4.10, STO-4.11).

use std::ffi::OsString;
use std::path::PathBuf;

use nucifraga_ports::Store;

use super::invented::KEY;
use super::owned::{conversation, open_as};
use super::restore::gone_on;
use super::state::{NEXT_YEAR, Place, texts};
use crate::layout::path as path_of;
use crate::{
    BackupFailure, Damage, Disk, Kept, OpenFailure, RestoreFailure, Resumed, Thing, VerifyFailure,
};

/// Something with this name, which no text gives.
fn not_text(start: &str) -> OsString {
    #[cfg(unix)]
    let end = std::os::unix::ffi::OsStringExt::from_vec(vec![0xff]);
    #[cfg(windows)]
    let end: OsString = std::os::windows::ffi::OsStringExt::from_wide(&[0xd800]);
    let mut name = OsString::from(start);
    name.push::<OsString>(end);
    name
}

/// How it is shown (TXT-1.5).
#[cfg(unix)]
const SHOWN: &str = "%FF";
#[cfg(windows)]
const SHOWN: &str = "%ED%A0%80";

impl Place {
    /// Somebody else leaves something with such a name in a folder, and gives where it is.
    fn leave(&self, folder: &str, start: &str) -> PathBuf {
        let folder = self.at(folder);
        if self.disk.look(&folder).is_err() {
            self.disk.make_folder(&folder).unwrap();
            self.disk.flush_folder(folder.parent().unwrap()).unwrap();
        }
        let path = folder.join(not_text(start));
        self.disk.write(&path, "of somebody");
        path
    }
}

#[test]
fn sto_4_2_in_a_backup_it_is_one_file_more_and_is_named() {
    for (folder, path) in [
        ("backup", ""),
        ("backup/keys/_", "keys/_/"),
        ("backup/streams/conversation/c1", "streams/conversation/c1/"),
    ] {
        let place = gone_on();
        let before = place.state("storage");
        place.leave(folder, "");
        let Err(VerifyFailure::Damaged(paths)) = place.verify("backup") else {
            panic!("{folder}");
        };
        assert_eq!(texts(&paths), [format!("{path}{SHOWN}")]);
        let refused = RestoreFailure::Backup(VerifyFailure::Damaged(paths));
        assert_eq!(place.restore(Kept::Prevents), Err(refused));
        assert!(place.state("storage") == before);
    }
}

/// A folder with such a name, and what is inside.
#[test]
fn sto_4_2_what_is_in_a_folder_with_such_a_name_is_named_too() {
    let place = gone_on();
    let folder = place.at("backup").join(not_text(""));
    place.disk.make_folder(&folder).unwrap();
    assert!(
        place.verify("backup").is_ok(),
        "without files it is nothing"
    );
    place.disk.write(&folder.join("a"), "of somebody");
    let Err(VerifyFailure::Damaged(paths)) = place.verify("backup") else {
        panic!();
    };
    assert_eq!(texts(&paths), [format!("{SHOWN}/a")]);
}

#[test]
fn sto_4_1_a_folder_with_it_is_not_empty() {
    let place = gone_on();
    let path = place.leave("other", "");
    let made = place.back_up_on(place.disk.clone(), KEY, "other", Damage::Stops);
    assert_eq!(made, Err(BackupFailure::NotEmpty));
    assert_eq!(place.restore_apart("other"), Err(RestoreFailure::NotEmpty));
    assert_eq!(
        place.disk.names(&place.at("other")).unwrap(),
        [path.file_name().unwrap()]
    );
    // The locks are of the true disk.
    std::fs::create_dir_all(place.at("other")).unwrap();
    let opened = open_as(&place.at("other"), place.disk.clone(), KEY, NEXT_YEAR);
    assert_eq!(
        opened.map(drop).err(),
        Some(OpenFailure::Damaged(path_of("format")))
    );
}

/// Wherever it is, each order ends, and what it deletes has nothing left.
#[test]
fn sto_4_11_a_restore_ends_although_it_is_in_what_is_deleted() {
    for folder in [
        "keys",
        "keys/_",
        "streams",
        "streams/conversation/c1",
        "blobs/conversation/c1",
        "reserve",
    ] {
        let place = gone_on();
        let good = place.state("backup");
        place.leave(&format!("storage/{folder}"), "");
        assert!(place.restore(Kept::Prevents).is_ok(), "{folder}");
        assert!(place.state("storage") == good, "{folder}");
        place.leave(&format!("storage/{folder}"), "");
        let again = place.restore(Kept::Stays);
        assert_eq!(
            again.map(|it| it.is_resumed),
            Ok(Resumed::Nothing),
            "{folder}"
        );
        assert!(place.state("storage") == good, "{folder}");
        let kept = place.again();
        assert_eq!(kept.keep(), Ok(Resumed::Nothing), "{folder}");
        assert!(!kept.has("storage/replaced"), "{folder}");
        assert!(place.undo().is_ok(), "{folder}");
        assert!(!place.has("storage/replaced") && !place.has("storage/restoring"));
        drop(place.open_at(NEXT_YEAR));
    }
}

/// In the first level it goes and comes back like any other thing of what there was.
#[test]
fn sto_4_10_in_the_first_level_it_goes_and_comes_back() {
    let place = gone_on();
    let path = place.leave("storage", "");
    let replaced = place.at("storage/replaced").join(not_text(""));
    let is_there = |path: &PathBuf| matches!(place.disk.look(path), Ok(Thing::File { .. }));
    assert!(place.restore(Kept::Prevents).is_ok());
    assert!(is_there(&replaced) && !is_there(&path));
    assert!(place.restore(Kept::Stays).is_ok());
    assert!(is_there(&replaced));
    assert!(place.undo().is_ok());
    assert!(is_there(&path) && !place.has("storage/replaced"));
    drop(place.open_at(NEXT_YEAR));
}

/// What was never whole goes at the start, and so does what is not of the reserve.
#[test]
fn sto_1_4_at_the_start_it_goes_like_any_other_that_was_never_whole() {
    let place = gone_on();
    let paths = [
        place.leave("storage", ".tmp-"),
        place.leave("storage/keys/_", ".tmp-"),
        place.leave("storage/streams/conversation/c1", ".tmp-"),
        place.leave("storage/reserve", ""),
    ];
    let opened = open_as(&place.at("storage"), place.disk.clone(), KEY, NEXT_YEAR).unwrap();
    assert_eq!(opened.closed, []);
    for path in paths {
        assert!(place.disk.look(&path).is_err(), "{}", path.display());
    }
}

#[test]
fn fmt_3_4_a_stream_with_it_is_deleted_whole() {
    let place = gone_on();
    place.leave("storage/streams/conversation/c1", "");
    place.leave("storage/blobs/conversation/c1", "");
    place
        .open_at(NEXT_YEAR)
        .delete(&conversation("c1"))
        .unwrap();
    assert!(!place.has("storage/streams/conversation/c1"));
    assert!(!place.has("storage/blobs/conversation/c1"));
}

/// The true disk gives it too. Only Linux lets a file have such a name.
#[cfg(target_os = "linux")]
#[test]
fn sto_4_2_the_disk_of_the_computer_gives_it() {
    let scratch = super::invented::Scratch::new();
    std::fs::write(scratch.path().join(not_text("a")), "").unwrap();
    std::fs::write(scratch.path().join("b"), "").unwrap();
    let names = crate::SystemDisk.names(scratch.path()).unwrap();
    assert_eq!(names, [not_text("a"), "b".into()]);
}
