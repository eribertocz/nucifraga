//! What each order of `restore` admits and what it leaves (STO-4.10, STO-4.11).

use std::path::Path;
use std::path::PathBuf;

use nucifraga_contracts::{Hash, UtcInstant};
use nucifraga_ports::{Owner, Store, StoreFailure, StoredPath};

use super::forgetful::{Fault, ForgetfulDisk};
use super::invented::{KEY, key, names_on, paths_on};
use super::owned::{SAID, ana, contents, open_as, talk, written};
use super::state::{
    COMPANY, NEXT_YEAR, OLD_COMPANY, PERSON, Place, TALK, everything_opens, outside, texts,
};
use super::while_used::Meanwhile;
use crate::layout::path;
use crate::{
    Before, ChangeFailure, Damage, Disk, Kept, KeyChange, OpenFailure, Place as Into,
    RestoreFailure, RestoreOrder, Restored, Resumed, Undone, VerifyFailure, change_key, keep,
    restore, undo,
};

const ANOTHER: u8 = 0x3c;

impl Place {
    pub(super) fn restore(&self, kept: Kept) -> Result<Restored, RestoreFailure> {
        let path = self.at("storage");
        self.restore_as(KEY, "backup", Into::Storage { path, kept })
    }

    pub(super) fn restore_apart(&self, folder: &str) -> Result<Restored, RestoreFailure> {
        self.restore_as(KEY, "backup", Into::Apart(self.at(folder)))
    }

    pub(super) fn restore_as(
        &self,
        byte: u8,
        source: &str,
        place: Into,
    ) -> Result<Restored, RestoreFailure> {
        let order = RestoreOrder {
            source: self.at(source),
            key: &key(byte),
            place,
        };
        restore(&order, outside(self.disk.clone()))
    }

    pub(super) fn undo(&self) -> Result<Undone, RestoreFailure> {
        undo(self.at("storage"), &key(KEY), outside(self.disk.clone()))
    }

    pub(super) fn keep(&self) -> Result<Resumed, RestoreFailure> {
        keep(self.at("storage"), outside(self.disk.clone()))
    }

    /// Writes one event more, so that what there is is not what was copied.
    pub(super) fn go_on(&self) {
        let store = self.open_at(NEXT_YEAR);
        written(&store, "c1", 4, &talk(), "later");
    }

    pub(super) fn storage(&self) -> Into {
        Into::Storage {
            path: self.at("storage"),
            kept: Kept::Prevents,
        }
    }
}

/// A storage that went on after its backup.
pub(super) fn gone_on() -> Place {
    let place = Place::new();
    assert!(place.back_up(Damage::Stops).is_ok());
    place.go_on();
    place
}

fn undone(closed: Vec<&str>) -> Undone {
    Undone {
        closed: closed.into_iter().map(path).collect(),
        is_resumed: Resumed::Nothing,
    }
}

#[test]
fn sto_4_10_what_was_copied_takes_its_place_and_what_there_was_is_kept_until_somebody_says() {
    let place = gone_on();
    place.write("storage/of-somebody", "a");
    place.write("storage/lost+found/a", "of the system");
    let [before, copied] = ["storage", "backup"].map(|folder| place.state(folder));
    assert!(before != copied);
    let restored = place.restore(Kept::Prevents).unwrap();
    assert_eq!(restored.at, UtcInstant::ours(NEXT_YEAR).unwrap());
    assert_eq!(restored.is_resumed, Resumed::Nothing);
    assert!(place.state("storage") == copied && place.state("storage/replaced") == before);
    // With the file of somebody.
    let size = before.values().map(Vec::len).sum::<usize>() + 1;
    assert_eq!(restored.before, Before::Bytes(size as u64));
    assert!(place.has("storage/replaced/of-somebody") && place.has("storage/lost+found/a"));
    everything_opens(&place.open_at(NEXT_YEAR), "restored");
    // Nothing deletes it by itself, and nothing goes on without a word about it.
    for _ in 0..5 {
        let store = place.open_at(NEXT_YEAR);
        assert_eq!(store.kept(), Ok(Some(size as u64)));
        drop(store);
        let refused = place.restore(Kept::Prevents);
        assert_eq!(refused, Err(RestoreFailure::RestoredBefore));
    }
    assert!(place.state("storage/replaced") == before);
    assert_eq!(place.keep(), Ok(Resumed::Nothing));
    assert!(place.state("storage") == copied && !place.has("storage/replaced"));
    assert_eq!(place.open_at(NEXT_YEAR).kept(), Ok(None));
    assert_eq!(place.keep(), Err(RestoreFailure::NothingKept));
    assert_eq!(place.undo(), Err(RestoreFailure::NothingKept));
    // The next one keeps what there is now.
    place.go_on();
    let now = place.state("storage");
    drop(place.restore(Kept::Prevents).unwrap());
    assert!(place.state("storage/replaced") == now);
}

#[test]
fn sto_4_10_with_again_what_was_kept_first_stays() {
    let place = gone_on();
    let before = place.state("storage");
    // Without anything kept, it is as any other one.
    drop(place.restore(Kept::Stays).unwrap());
    assert!(place.state("storage/replaced") == before);
    for _ in 0..2 {
        place.go_on();
        drop(place.restore(Kept::Stays).unwrap());
        assert!(place.state("storage") == place.state("backup"));
        assert!(place.state("storage/replaced") == before);
    }
    assert_eq!(place.undo(), Ok(undone(vec![])));
    assert!(place.state("storage") == before && !place.has("storage/replaced"));
    assert_eq!(place.undo(), Err(RestoreFailure::NothingKept));
}

/// It says nothing of what there was before, so the present state is not deleted.
#[test]
fn sto_4_10_an_empty_folder_keeps_nothing() {
    let place = gone_on();
    let before = place.state("storage");
    place
        .disk
        .make_folder(&place.at("storage/replaced"))
        .unwrap();
    assert_eq!(place.keep(), Err(RestoreFailure::NothingKept));
    assert_eq!(place.undo(), Err(RestoreFailure::NothingKept));
    drop(place.restore(Kept::Stays).unwrap());
    assert!(place.state("storage/replaced") == before);
}

/// In another computer: there was nothing, so nothing is kept, and the same order may be repeated.
#[test]
fn sto_4_10_over_nothing_nothing_is_kept() {
    let place = gone_on();
    for (folder, holds) in [
        ("new", None),
        ("apart", None),
        ("other", Some("lost+found/a")),
    ] {
        // For the locks, which are of the true system.
        std::fs::create_dir_all(place.at(folder)).unwrap();
        if let Some(holds) = holds {
            place.write(&format!("{folder}/{holds}"), "");
        }
        let restored = || {
            let path = place.at(folder);
            place.restore_as(
                KEY,
                "backup",
                Into::Storage {
                    path,
                    kept: Kept::Prevents,
                },
            )
        };
        assert_eq!(restored().unwrap().before, Before::Nothing);
        assert!(place.state(folder) == place.state("backup"));
        assert!(!place.has(&format!("{folder}/replaced")));
        // Now there is something, and the next one keeps it as always.
        assert!(matches!(restored().unwrap().before, Before::Bytes(_)));
        assert_eq!(restored(), Err(RestoreFailure::RestoredBefore));
    }
}

#[test]
fn sto_4_10_a_backup_that_does_not_serve_changes_nothing() {
    let place = gone_on();
    let before = paths_on(&place.disk, &place.at("storage"));
    let is_the_same = || assert_eq!(paths_on(&place.disk, &place.at("storage")), before);
    // One made before the key was changed. The one of now is asked for, and nothing is told of the backup.
    let refused = place.restore_as(ANOTHER, "backup", place.storage());
    assert_eq!(refused, Err(RestoreFailure::Storage(OpenFailure::Key)));
    is_the_same();
    for source in ["nothing", "backup/format"] {
        let refused = place.restore_as(KEY, source, place.storage());
        assert_eq!(
            refused,
            Err(RestoreFailure::Backup(VerifyFailure::NoFolder))
        );
    }
    for name in [TALK, "installation", "backup.sha256"] {
        place.harm(&format!("backup/{name}"));
        let refused = place.restore(Kept::Stays);
        assert!(matches!(
            refused,
            Err(RestoreFailure::Backup(VerifyFailure::Damaged(_)))
        ));
        place.harm(&format!("backup/{name}"));
        is_the_same();
    }
    place.write("backup/format", "nucifraga 2\n");
    let newer = RestoreFailure::Backup(VerifyFailure::Newer);
    assert_eq!(place.restore(Kept::Prevents), Err(newer));
    is_the_same();
}

#[test]
fn sto_4_10_in_a_folder_that_never_was_a_storage_nothing_is_written() {
    let place = Place::empty();
    place.write("storage/of-somebody", "a");
    assert_eq!(place.undo(), Err(RestoreFailure::NothingKept));
    assert_eq!(place.keep(), Err(RestoreFailure::NothingKept));
    // Those of the locks are of the true system.
    assert_eq!(super::invented::paths(&place.at("storage")), [""; 0]);
    let gone = keep(place.at("nothing"), outside(place.disk.clone()));
    let unavailable = RestoreFailure::Storage(OpenFailure::Unavailable);
    assert_eq!(gone, Err(unavailable));
}

/// Its key in use of the company alone does not open, so no installation key serves for it. It is not solved in the storage.
#[test]
fn sto_4_10_a_backup_without_the_key_in_use_of_the_company_is_refused() {
    let place = gone_on();
    let names = place.read("backup/keys/_/names");
    let mut index = place.index("backup");
    let mut files = index.files.items().to_vec();
    let company = files
        .iter_mut()
        .find(|file| file.path.as_str() == COMPANY)
        .unwrap();
    company.sha256 = Hash::of_bytes(&names);
    company.size = nucifraga_contracts::Whole::new(i64::try_from(names.len()).unwrap()).unwrap();
    index.files = nucifraga_contracts::List::new(files).unwrap();
    let index = nucifraga_contracts::Shape::to_json(&index).canonical();
    place.write(&format!("backup/{COMPANY}"), names);
    place.write("backup/backup.sha256", crate::summed::line(&index));
    place.write("backup/backup.json", index);
    drop(place.verify("backup").unwrap());
    assert_eq!(
        place.restore(Kept::Prevents),
        Err(RestoreFailure::Storage(OpenFailure::Key))
    );
}

/// The state of a later version is not looked at: this is how one goes back to this one.
#[test]
fn fmt_3_6_a_backup_takes_the_place_of_a_state_of_a_later_version_also_if_it_is_cut() {
    let whole = gone_on();
    for calls in 0.. {
        let place = whole.again();
        place.write("storage/format", "nucifraga 2\n");
        place.disk.put(Fault::Cut(calls));
        let is_done = place.restore(Kept::Prevents).is_ok();
        place.disk.put(Fault::None);
        let is_begun = place.has("storage/restoring/complete");
        let opened = open_as(&place.at("storage"), place.disk.clone(), KEY, NEXT_YEAR).map(drop);
        if is_begun || is_done {
            assert_eq!(opened, Ok(()), "{calls}");
        } else if opened.is_err() {
            assert_eq!(opened, Err(OpenFailure::Newer), "{calls}");
        }
        if is_done {
            // And it does not come back to this version.
            let newer = RestoreFailure::Storage(OpenFailure::Newer);
            assert_eq!(place.undo(), Err(newer));
            assert_eq!(place.read("storage/replaced/format"), b"nucifraga 2\n");
            break;
        }
    }
}

#[test]
fn sto_4_10_nobody_restores_a_storage_that_is_in_use_or_that_is_being_copied() {
    let place = gone_on();
    let store = place.open_at(NEXT_YEAR);
    let locked = || RestoreFailure::Storage(OpenFailure::Locked);
    assert_eq!(place.restore(Kept::Stays), Err(locked()));
    assert_eq!(place.undo(), Err(locked()));
    assert_eq!(place.keep(), Err(locked()));
    // Apart, it does not notice it.
    drop(place.restore_apart("apart").unwrap());
    assert!(place.state("apart") == place.state("backup"));
    written(&store, "c1", 5, &talk(), SAID);
    drop(store);
    let files = crate::files::Files {
        storage: place.at("storage"),
        sign: "lock",
        disk: std::sync::Arc::new(place.disk.clone()),
        randomness: std::sync::Arc::new(super::invented::Chance),
    };
    let copying = crate::lock::Lock::share(&files, "copying").unwrap();
    assert_eq!(place.restore(Kept::Stays), Err(locked()));
    assert_eq!(place.undo(), Err(locked()));
    assert_eq!(
        change(&place),
        Err(ChangeFailure::Storage(OpenFailure::Locked))
    );
    // The start does not need it when nothing is half done, and it does when it has to end a restore.
    drop(place.open_at(NEXT_YEAR));
    drop(copying);
    cut_when_complete(&place);
    let _copying = crate::lock::Lock::share(&files, "copying").unwrap();
    let opened = open_as(&place.at("storage"), place.disk.clone(), KEY, NEXT_YEAR).map(drop);
    assert_eq!(opened, Err(OpenFailure::Locked));
}

fn change(place: &Place) -> Result<(), ChangeFailure> {
    place.write("new.key", "3c".repeat(32));
    let change = KeyChange {
        storage: place.at("storage"),
        from: &key(KEY),
        to: &key(ANOTHER),
        file: &place.at("new.key"),
        damage: Damage::Stops,
    };
    let disk: Box<dyn Disk> = Box::new(place.disk.clone());
    change_key(&change, disk, Box::new(super::invented::Chance))
}

/// Cuts a restore as soon as all that comes in is there.
fn cut_when_complete(place: &Place) {
    for calls in 0.. {
        place.disk.put(Fault::Cut(calls));
        assert!(place.restore(Kept::Stays).is_err());
        place.disk.put(Fault::None);
        if place.has("storage/restoring/complete") {
            return;
        }
    }
}

#[test]
fn sto_4_11_while_a_restore_is_half_done_nobody_copies_nor_changes_the_key() {
    let place = gone_on();
    cut_when_complete(&place);
    let before = paths_on(&place.disk, &place.at("storage"));
    let half_done = || OpenFailure::RestoreHalfDone;
    let refused = place.back_up_on(place.disk.clone(), KEY, "other", Damage::Stays);
    assert_eq!(refused, Err(crate::BackupFailure::Storage(half_done())));
    assert_eq!(change(&place), Err(ChangeFailure::Storage(half_done())));
    assert_eq!(paths_on(&place.disk, &place.at("storage")), before);
    // The same order ends it, and says so.
    assert_eq!(
        place.restore(Kept::Prevents).unwrap().is_resumed,
        Resumed::Restore
    );
    assert!(place.state("storage") == place.state("backup"));
    assert_eq!(change(&place), Ok(()));
}

/// `complete` is what the disk changed. What there is is not touched, because nobody knows which step it was.
#[test]
fn sto_4_11_a_restore_whose_mark_is_damaged_touches_nothing() {
    let whole = gone_on();
    cut_when_complete(&whole);
    for content in [
        "",
        "first\n",
        "first\n-\nformat\n",
        "other\n-\nformat\n",
        "undo\nformat\n",
        "undo\n-\n",
        "undo\n-\nformat",
        "undo\n-\nreserve\n",
        "undo\n-\nkeys/_\n",
        "undo\n-\nnothing\n",
    ] {
        let place = whole.again();
        place.write("storage/restoring/complete", content);
        let before = held(&place);
        let damaged = OpenFailure::Damaged(path("restoring/complete"));
        let opened = open_as(&place.at("storage"), place.disk.clone(), KEY, NEXT_YEAR).map(drop);
        assert_eq!(opened, Err(damaged.clone()), "{content}");
        assert_eq!(place.keep(), Err(RestoreFailure::Storage(damaged)));
        assert!(held(&place) == before, "{content}");
    }
}

/// A folder in the place of `complete`.
#[test]
fn sto_4_11_something_else_in_the_place_of_the_mark_touches_nothing() {
    let place = gone_on();
    cut_when_complete(&place);
    let before = held(&place);
    let mark = place.at("storage/restoring/complete");
    place.disk.remove(&mark).unwrap();
    place.disk.make_folder(&mark).unwrap();
    let damaged = OpenFailure::Damaged(path("restoring/complete"));
    assert_eq!(place.undo(), Err(RestoreFailure::Storage(damaged)));
    assert!(held(&place) == before);
}

/// The state that there is and the one that comes in.
fn held(place: &Place) -> [std::collections::BTreeMap<String, Vec<u8>>; 2] {
    ["storage", "storage/restoring"].map(|folder| place.state(folder))
}

/// Somebody took away part of what came in: the state of before stays whole.
#[test]
fn sto_4_11_what_is_missing_of_what_comes_in_never_mixes_two_states() {
    let place = gone_on();
    let before = place.state("storage");
    cut_when_complete(&place);
    place
        .disk
        .remove(&place.at("storage/restoring/format"))
        .unwrap();
    let opened = open_as(&place.at("storage"), place.disk.clone(), KEY, NEXT_YEAR).map(drop);
    assert_eq!(
        opened,
        Err(OpenFailure::Damaged(path("restoring/complete")))
    );
    assert!(place.state("storage") == before);
}

#[test]
fn sto_4_11_apart_the_directory_has_to_be_empty() {
    let place = gone_on();
    for (holds, admits) in [
        ("lock", true),
        ("copying", true),
        ("lost+found/a", true),
        ("restoring/format", true),
        ("a", false),
        ("format", false),
        ("reserve/space", false),
        ("replaced/format", false),
        ("restoring/complete", false),
    ] {
        place.write(&format!("apart/{holds}"), "");
        let before = paths_on(&place.disk, &place.at("apart"));
        let answer = place.restore_apart("apart");
        if admits {
            assert_eq!(
                answer.map(|restored| restored.before),
                Ok(Before::Nothing),
                "{holds}"
            );
            assert!(place.state("apart") == place.state("backup"));
            assert_eq!(place.restore_apart("apart"), Err(RestoreFailure::NotEmpty));
        } else {
            assert_eq!(answer, Err(RestoreFailure::NotEmpty), "{holds}");
            assert_eq!(paths_on(&place.disk, &place.at("apart")), before, "{holds}");
        }
        clear(&place.disk, place.at("apart"));
    }
    // A restore of a storage that was cut is not one of these.
    cut_when_complete(&place);
    assert_eq!(
        place.restore_apart("storage"),
        Err(RestoreFailure::NotEmpty)
    );
    let missing = place.restore_apart("not/there");
    assert_eq!(
        missing,
        Err(RestoreFailure::Storage(OpenFailure::Unavailable))
    );
}

fn clear(disk: &ForgetfulDisk, folder: PathBuf) {
    for name in disk.names(&folder).unwrap() {
        let path = folder.join(name);
        if disk.names(&path).is_ok() {
            clear(disk, path.clone());
            disk.remove_folder(&path).unwrap();
        } else {
            disk.remove(&path).unwrap();
        }
    }
    for lock in ["lock", "copying"] {
        std::fs::remove_file(folder.join(lock)).unwrap_or_default();
    }
}

/// The key that nothing works without, or another one, or `format`.
type Harm = (&'static str, fn(&Place), OpenFailure);

#[test]
fn sto_4_11_what_was_kept_and_does_not_serve_does_not_come_back() {
    let replaced = |name: &str| path(&format!("replaced/{name}"));
    let harms: [Harm; 8] = [
        (
            "no format",
            |place| {
                place
                    .disk
                    .remove(&place.at("storage/replaced/format"))
                    .unwrap()
            },
            OpenFailure::Damaged(replaced("format")),
        ),
        (
            "a later format",
            |place| place.write("storage/replaced/format", "nucifraga 9\n"),
            OpenFailure::Newer,
        ),
        (
            "installation",
            |place| place.harm("storage/replaced/installation"),
            OpenFailure::Damaged(replaced("installation")),
        ),
        (
            "names",
            |place| place.harm("storage/replaced/keys/_/names"),
            OpenFailure::Damaged(replaced("keys/_/names")),
        ),
        (
            "company",
            |place| place.harm(&format!("storage/replaced/{COMPANY}")),
            OpenFailure::Damaged(replaced(COMPANY)),
        ),
        (
            "company of another place",
            |place| {
                let other = place.read("storage/replaced/keys/_/names");
                place.write(&format!("storage/replaced/{COMPANY}"), other);
            },
            OpenFailure::OneKey(replaced(COMPANY)),
        ),
        (
            "names of another place",
            |place| {
                let other = place.read(&format!("storage/replaced/{COMPANY}"));
                place.write("storage/replaced/keys/_/names", other);
            },
            OpenFailure::Key,
        ),
        (
            "all of another key",
            |place| {
                for name in ["keys/_/names", COMPANY] {
                    let other = place.read(&format!("storage/replaced/{PERSON}"));
                    place.write(&format!("storage/replaced/{name}"), other);
                }
            },
            OpenFailure::Key,
        ),
    ];
    let whole = gone_on();
    drop(whole.restore(Kept::Prevents).unwrap());
    for (what, harm, failure) in harms {
        let place = whole.again();
        harm(&place);
        let before = ["storage", "storage/replaced"].map(|folder| place.state(folder));
        assert_eq!(
            place.undo(),
            Err(RestoreFailure::Storage(failure)),
            "{what}"
        );
        let after = ["storage", "storage/replaced"].map(|folder| place.state(folder));
        assert!(before == after, "{what}");
        everything_opens(&place.open_at(NEXT_YEAR), what);
    }
}

/// The backup is in its place, and the disk does not say how much what there was takes.
#[test]
fn sto_4_10_a_restore_that_ended_is_never_told_as_failed_for_what_is_kept() {
    for refused in ["storage/replaced/streams", "replaced/blobs/conversation"] {
        let place = gone_on();
        let good = place.state("backup");
        place.disk.put(Fault::Denied(refused));
        let restored = place.restore(Kept::Prevents);
        place.disk.put(Fault::None);
        assert_eq!(
            restored.map(|it| it.before),
            Ok(Before::Unknown),
            "{refused}"
        );
        assert!(place.state("storage") == good, "{refused}");
    }
}

/// The disk of the backup stops giving its keys at any moment: it is never the storage in use that fails.
#[test]
fn sto_4_10_what_the_backup_does_not_give_is_never_told_as_of_the_storage() {
    let whole = gone_on();
    let mut refused = 0;
    for calls in 0.. {
        let place = whole.again();
        let faulty = place.disk.clone();
        let act = Box::new(move || faulty.put(Fault::Closed("backup/keys")));
        let disk = Meanwhile::new(place.disk.clone(), calls, act);
        let order = RestoreOrder {
            source: place.at("backup"),
            key: &key(KEY),
            place: place.storage(),
        };
        let restored = restore(&order, outside(disk.clone()));
        if restored.is_err() {
            refused += 1;
            let of_the_backup = RestoreFailure::Backup(VerifyFailure::Unavailable);
            assert_eq!(restored, Err(of_the_backup), "{calls} calls");
        }
        if !disk.has_acted() {
            break;
        }
    }
    assert!(refused > 20, "{refused}");
}

/// It would be taken for the right key only after everything was changed.
#[test]
fn sto_4_10_a_key_that_does_not_open_and_that_the_backup_does_not_name_prevents_it() {
    let place = gone_on();
    let other = place.read("storage/keys/_/names");
    place.write(&format!("storage/{PERSON}"), other);
    let order = |destination| place.back_up_on(place.disk.clone(), KEY, destination, Damage::Stays);
    assert!(order("other").is_ok());
    let source = |name: &str| place.restore_as(KEY, name, place.storage());
    let before = place.state("storage");
    super::verify::changed(&place, "other", |index| {
        index.damaged = nucifraga_contracts::DistinctList::new(Vec::new()).unwrap();
    });
    assert!(place.verify("other").is_ok());
    let refused = RestoreFailure::Storage(OpenFailure::Key);
    assert_eq!(source("other"), Err(refused));
    assert!(place.state("storage") == before && !place.has("storage/restoring"));
}

/// Whoever repeats one that was cut is told the same as whoever was not cut.
#[test]
fn sto_4_10_an_undoing_that_was_cut_names_the_same_keys_when_it_is_repeated() {
    let whole = gone_on();
    whole.harm(&format!("storage/{PERSON}"));
    drop(whole.restore(Kept::Prevents).unwrap());
    let mut repeated = 0;
    for calls in 0.. {
        let place = whole.again();
        place.disk.put(Fault::Cut(calls));
        let is_done = place.undo().is_ok();
        place.disk.put(Fault::None);
        if is_done {
            break;
        }
        match place.undo() {
            Ok(undone) => {
                assert_eq!(texts(&undone.closed), [PERSON], "{calls} calls");
                repeated += usize::from(undone.is_resumed == Resumed::Restore);
            }
            refused => assert_eq!(refused, Err(RestoreFailure::NothingKept), "{calls} calls"),
        }
    }
    assert!(repeated > 5, "{repeated}");
}

/// What cannot be taken away from what is kept is told at the start, and closes nothing else.
#[test]
fn sto_1_4_what_was_never_whole_in_what_is_kept_is_told_if_it_stays() {
    let place = gone_on();
    drop(place.restore(Kept::Prevents).unwrap());
    place.write("storage/replaced/.tmp-1", "half");
    place.write("storage/replaced/.tmp-2/a", "half");
    let opened = open_as(&place.at("storage"), place.disk.clone(), KEY, NEXT_YEAR).unwrap();
    let told = StoreFailure::Damaged(path("replaced/.tmp-2"));
    assert_eq!(opened.closed, [told]);
    assert!(!place.has("storage/replaced/.tmp-1"));
}

/// It is what there was. Of the other keys, only those of the first level are looked at.
#[test]
fn sto_4_11_what_was_damaged_before_comes_back_as_it_was_and_is_told() {
    let place = gone_on();
    place.harm(&format!("storage/{PERSON}"));
    place.harm(&format!("storage/{TALK}"));
    let other = place.read("storage/keys/_/names");
    place.write(&format!("storage/{OLD_COMPANY}"), other);
    let before = place.state("storage");
    drop(place.restore(Kept::Prevents).unwrap());
    let [old_company, person] = [OLD_COMPANY, PERSON];
    assert_eq!(place.undo(), Ok(undone(vec![&old_company, &person])));
    assert!(place.state("storage") == before);
}

#[test]
fn sto_4_12_what_was_damaged_is_restored_as_it_was_and_three_rounds_change_nothing() {
    let last = "streams/conversation/c1/000000000004";
    let hole = "streams/conversation/words/000000000002";
    let place = Place::new();
    for name in [last, PERSON, OLD_COMPANY] {
        place.harm(&format!("storage/{name}"));
    }
    let wrapped = place.read("storage/keys/_/names");
    place.write("storage/keys/bob/person-1", wrapped);
    place
        .disk
        .remove(&place.at(&format!("storage/{hole}")))
        .unwrap();
    let before = place.state("storage");
    for round in 0..3 {
        let backup = format!("backup-{round}");
        assert!(
            place
                .back_up_on(place.disk.clone(), KEY, &backup, Damage::Stays)
                .is_ok()
        );
        let path = place.at("storage");
        let restored = place.restore_as(
            KEY,
            &backup,
            Into::Storage {
                path,
                kept: Kept::Stays,
            },
        );
        let restored = restored.unwrap();
        let expected = [OLD_COMPANY, PERSON, "keys/bob/person-1", last, hole];
        assert_eq!(texts(&restored.damaged), expected);
        assert!(place.state("storage") == before, "{round}");
        let store = place.open_at(NEXT_YEAR);
        assert_eq!(contents(&store, "clear").unwrap().len(), 4);
        assert_eq!(
            contents(&store, "words").map(drop),
            Err(StoreFailure::Damaged(path_of(hole)))
        );
    }
}

fn path_of(name: &str) -> nucifraga_ports::StoredPath {
    path(name)
}

/// The one of then goes on, and a year after another one begins (STO-3.2).
#[test]
fn sto_3_2_after_a_restore_a_new_key_begins_when_it_is_time_and_the_old_ones_still_open() {
    let place = gone_on();
    drop(place.restore(Kept::Prevents).unwrap());
    let before = place.state("storage");
    let later = open_as(
        &place.at("storage"),
        place.disk.clone(),
        KEY,
        "2029-01-01T00:00:00.000Z",
    );
    let store = later.unwrap().directory;
    written(&store, "company", 4, &Owner::Company, "new");
    written(&store, "words", 4, &Owner::Person(ana(None)), "new");
    let after = place.state("storage");
    let new: Vec<&String> = after
        .keys()
        .filter(|name| !before.contains_key(*name) && name.starts_with("keys/"))
        .collect();
    assert_eq!(new.len(), 2, "{new:?}");
    for id in ["company", "words", "c1"] {
        let said = contents(&store, id).unwrap();
        assert!(
            said.iter()
                .all(|content| matches!(content, nucifraga_ports::Content::Readable(_)))
        );
    }
    store.destroy(&ana(None)).unwrap();
}

/// Without room, what was being brought goes, and there is what there was.
#[test]
fn sto_4_10_a_restore_that_fails_before_it_is_complete_leaves_nothing_of_it() {
    use std::io::ErrorKind;
    let whole = gone_on();
    for calls in 0.. {
        let place = whole.again();
        let before = place.state("storage");
        place.disk.put(Fault::Once(calls, ErrorKind::StorageFull));
        let restored = place.restore(Kept::Prevents);
        let has_failed = place.disk.failed();
        place.disk.put(Fault::None);
        if !has_failed {
            assert!(calls > 50 && restored.is_ok());
            break;
        }
        let when = format!("{calls} calls");
        assert!(restored.is_err(), "{when}");
        if !place.has("storage/restoring/complete") && !place.has("storage/replaced") {
            assert_eq!(restored, Err(RestoreFailure::Full), "{when}");
            assert!(place.state("storage") == before, "{when}");
            assert!(!place.has("storage/restoring"), "{when}");
        }
    }
}

/// From some moment the disk does not let anything be written nor deleted, not even what was being brought.
#[test]
fn sto_4_10_what_a_failed_restore_could_not_delete_mixes_nothing_and_whether_it_goes_on_is_told() {
    let whole = gone_on();
    let [mut unfinished, mut half_done] = [0, 0];
    let mut told_before_any_move = Vec::new();
    for calls in 0.. {
        let place = whole.again();
        let [before, good] = ["storage", "backup"].map(|folder| place.state(folder));
        let faulty = place.disk.clone();
        let act = Box::new(move || faulty.put(Fault::ReadOnly));
        let disk = Meanwhile::new(place.disk.clone(), calls, act);
        let order = RestoreOrder {
            source: place.at("backup"),
            key: &key(KEY),
            place: place.storage(),
        };
        let restored = restore(&order, outside(disk.clone()));
        if !disk.has_acted() {
            break;
        }
        place.disk.put(Fault::None);
        let is_told = matches!(restored, Err(RestoreFailure::Cut(_)));
        if let Err(RestoreFailure::Cut(Some(inside))) = &restored
            && place.state("storage") == before
        {
            told_before_any_move.push(inside.as_str().to_owned());
        }
        let is_complete = place.has("storage/restoring/complete");
        let started = place.again();
        drop(started.open_at(NEXT_YEAR));
        let after_start = started.state("storage");
        // At the end there is only something to read.
        assert!(restored.is_err() || place.state("storage") == good);
        // Here nothing is deleted either, so what is told is what there is.
        assert_eq!(is_told, is_complete, "{calls} calls");
        half_done += usize::from(is_told);
        if is_complete || place.has("storage/replaced") {
            assert!(after_start == good, "{calls} calls");
        } else {
            unfinished += usize::from(place.has("storage/restoring"));
            assert!(after_start == before, "{calls} calls");
        }
        assert!(!started.has("storage/restoring"), "{calls} calls");
        let again = place.restore(Kept::Stays);
        assert!(again.is_ok(), "{calls} calls: {again:?}");
        assert!(place.state("storage") == good, "{calls} calls");
        assert!(!place.has("storage/restoring"), "{calls} calls");
    }
    assert!(
        unfinished > 10 && half_done > 0,
        "{unfinished}, {half_done}"
    );
    // It said that it was complete, and that could not be taken back.
    let of_complete = "restoring/complete".to_owned();
    assert!(
        told_before_any_move.contains(&of_complete),
        "{told_before_any_move:?}"
    );
}

/// What it does not give is never taken for something else.
#[test]
fn sto_4_10_a_disk_that_fails_once_while_it_is_read_mixes_nothing() {
    let whole = gone_on();
    for looks in 0.. {
        let place = whole.again();
        let before = place.state("storage");
        place.disk.put(Fault::BlindOnce(looks));
        let restored = place.restore(Kept::Prevents);
        let has_failed = place.disk.failed();
        place.disk.put(Fault::None);
        drop(place.open_at(NEXT_YEAR));
        let now = place.state("storage");
        assert!(
            now == before || now == place.state("backup"),
            "{looks} looks"
        );
        if !has_failed {
            assert!(restored.is_ok() && looks > 50);
            break;
        }
    }
}

/// If not even whether it goes on can be looked at, it is told as if it did: nobody may believe that there is what there was.
#[test]
fn sto_4_11_with_a_disk_that_no_longer_answers_a_restore_is_told_as_half_done() {
    let whole = gone_on();
    let mut told = 0;
    for calls in 0.. {
        let place = whole.again();
        place.disk.put(Fault::Cut(calls));
        let restored = place.restore(Kept::Prevents);
        let has_failed = place.disk.failed();
        place.disk.put(Fault::None);
        if matches!(restored, Err(RestoreFailure::Cut(_))) {
            told += 1;
        } else if restored.is_err() {
            // Nothing had been moved yet.
            assert!(
                place.state("storage") == whole.state("storage"),
                "{calls} calls"
            );
        }
        if !has_failed {
            break;
        }
    }
    assert!(told > 5, "{told}");
}

/// What is told is the path that the disk refused, inside the folder, or the entry of the first level that holds it.
fn is_what_was_refused(folder: &Path, refused: &Path, told: Option<&StoredPath>, when: &str) {
    let refused = refused.strip_prefix(folder).unwrap();
    let is_right = match told {
        // The folder itself.
        None => refused == Path::new(""),
        Some(told) => refused.starts_with(told.as_str()),
    };
    assert!(is_right, "{when}: {}", refused.display());
}

/// Whatever fails while `complete` is there, the next start ends it, and with some orders that deletes the state of now.
#[test]
fn sto_4_11_what_fails_with_a_restore_half_done_is_told_as_such() {
    use std::io::ErrorKind;
    let first = gone_on();
    let second = first.again();
    assert!(second.restore(Kept::Prevents).is_ok());
    second.go_on();
    let orders: [(&Place, &str, Order); 5] = [
        (&first, "storage", |place| {
            place.restore(Kept::Prevents).map(drop)
        }),
        (&second, "storage", |place| {
            place.restore(Kept::Stays).map(drop)
        }),
        (&second, "storage", |place| place.undo().map(drop)),
        (&second, "storage", |place| place.keep().map(drop)),
        (&first, "apart", |place| {
            place.restore_apart("apart").map(drop)
        }),
    ];
    for (number, (whole, folder, order)) in orders.into_iter().enumerate() {
        let mut told = 0;
        for reason in [ErrorKind::Other, ErrorKind::StorageFull] {
            for calls in 0.. {
                let place = whole.again();
                place.disk.put(Fault::Once(calls, reason));
                let done = order(&place);
                let has_failed = place.disk.failed();
                place.disk.put(Fault::None);
                if !has_failed {
                    assert!(done.is_ok());
                    break;
                }
                let is_cut = ["restoring/complete", "replaced/complete"];
                let is_cut = is_cut
                    .iter()
                    .any(|name| place.has(&format!("{folder}/{name}")));
                let when = format!("order {number}, {calls} calls: {done:?}");
                assert!(
                    !is_cut || matches!(done, Err(RestoreFailure::Cut(_))),
                    "{when}"
                );
                if let Err(RestoreFailure::Cut(inside)) = &done {
                    told += 1;
                    let refused = place.disk.refused().unwrap();
                    is_what_was_refused(&place.at(folder), &refused, inside.as_ref(), &when);
                    assert!(
                        place.has(&format!("{folder}/restoring")) || is_cut,
                        "{when}"
                    );
                    let again = order(&place);
                    let is_over = [RestoreFailure::NothingKept, RestoreFailure::NotEmpty];
                    assert!(
                        again.is_ok() || again.is_err_and(|failure| is_over.contains(&failure)),
                        "{when}"
                    );
                }
            }
        }
        // To accept what was restored does not leave anything half done.
        assert_eq!(told > 5, number != 3, "order {number}: {told}");
    }
}

/// Nothing was begun, so it is not half done.
#[test]
fn sto_4_10_an_undoing_without_room_says_that_there_is_none() {
    let place = gone_on();
    assert!(place.restore(Kept::Prevents).is_ok());
    let before = place.state("storage");
    place.disk.leave_space(3);
    assert_eq!(place.undo(), Err(RestoreFailure::Full));
    assert!(place.state("storage") == before);
}

/// A copy apart where somebody puts something meanwhile: it is not ours to delete.
#[test]
fn sto_4_11_what_somebody_puts_where_a_restore_apart_was_cut_is_not_deleted() {
    let place = gone_on();
    for calls in 0.. {
        place.disk.put(Fault::Cut(calls));
        assert!(place.restore_apart("apart").is_err());
        place.disk.put(Fault::None);
        if place.has("apart/restoring/complete") {
            break;
        }
    }
    place.write("apart/of-somebody", "mine");
    assert!(place.restore_apart("apart").is_ok());
    assert_eq!(place.read("apart/of-somebody"), b"mine");
}

/// The folder may stop being empty until it has its lock.
#[test]
fn sto_4_11_a_folder_is_looked_at_again_once_it_is_locked() {
    let place = gone_on();
    // What comes in would not take its place, so nobody would look at it later.
    place.disk.put(Fault::MadeAtCopying("socket"));
    assert_eq!(place.restore_apart("apart"), Err(RestoreFailure::NotEmpty));
    place.disk.put(Fault::None);
    assert!(!place.has("apart/restoring") && !place.has("apart/format"));
}

/// Any name can be in `complete`, and no two are written the same. Only one like its own stays where it is.
#[test]
fn sto_4_10_no_entry_of_the_first_level_is_lost_whatever_its_name() {
    let names = [
        "a\nb",
        "a%0Ab",
        "a\u{7}",
        "a\u{85}",
        "100%",
        "é",
        "of-somebody",
    ];
    let place = gone_on();
    for name in names.iter().chain(&["complete"]) {
        place.write(&format!("storage/{name}"), name);
    }
    let there = |folder: &str, when: &str| {
        for name in names {
            let read = place.disk.read(&place.at(folder).join(name));
            assert_eq!(read.ok().as_deref(), Some(name.as_bytes()), "{when}");
        }
        assert_eq!(place.read("storage/complete"), b"complete", "{when}");
    };
    assert!(place.restore(Kept::Prevents).is_ok());
    drop(place.open_at(NEXT_YEAR));
    there("storage/replaced", "after a restore");
    assert!(place.restore(Kept::Stays).is_ok());
    there("storage/replaced", "after another one");
    let whole = place.again();
    assert!(place.undo().is_ok());
    drop(place.open_at(NEXT_YEAR));
    there("storage", "undone");
    // The same after any cut.
    for calls in 0.. {
        let place = whole.again();
        place.disk.put(Fault::Cut(calls));
        let is_done = place.undo().is_ok();
        place.disk.put(Fault::None);
        drop(place.open_at(NEXT_YEAR));
        let folder = if place.has("storage/replaced") {
            "storage/replaced"
        } else {
            "storage"
        };
        for name in names {
            let read = place.disk.read(&place.at(folder).join(name));
            assert_eq!(read.ok().as_deref(), Some(name.as_bytes()), "{calls} calls");
        }
        if is_done {
            break;
        }
    }
}

/// Only Nucifraga writes `complete`, so it is read whole: otherwise what there was would never come back.
#[test]
fn sto_4_11_complete_is_read_whatever_its_length() {
    let place = gone_on();
    for letter in ["a", "b", "c", "d", "e"] {
        place.write(&format!("storage/{}", letter.repeat(250_000)), letter);
    }
    let before = place.state("storage");
    assert!(place.restore(Kept::Prevents).is_ok());
    assert_eq!(place.undo(), Ok(undone(vec![])));
    assert!(
        place.state("storage") == before && place.has(&format!("storage/{}", "e".repeat(250_000)))
    );
}

/// A `complete` that came back would delete what is written after the start. The rest that is left harms nobody.
#[test]
fn sto_4_11_it_does_not_start_while_complete_may_come_back() {
    let place = gone_on();
    place.write("storage/restoring/half", "half");
    let open = || open_as(&place.at("storage"), place.disk.clone(), KEY, NEXT_YEAR);
    place.disk.put(Fault::Denied("storage/restoring"));
    assert_eq!(
        open().map(drop).err(),
        Some(OpenFailure::Restoring(path("restoring")))
    );
    // It has another name before it is deleted.
    place.disk.put(Fault::Denied("half"));
    let told = open().unwrap().closed;
    assert!(
        matches!(&told[..], [StoreFailure::Refused(path)] if path.as_str().starts_with(".tmp-")),
        "{told:?}"
    );
    place.disk.put(Fault::None);
    drop(place.open_at(NEXT_YEAR));
    let state = place.state("storage");
    let is_left = |path: &String| path.contains(".tmp-") || path.starts_with("restoring");
    assert!(!state.keys().any(is_left));
}

type Order = fn(&Place) -> Result<(), RestoreFailure>;

/// The same, of the other orders: each one is refused or does what it says, and the next one ends it.
#[test]
fn sto_4_11_a_disk_that_fails_once_while_it_is_read_mixes_nothing_in_the_other_orders() {
    let whole = gone_on();
    let before = whole.state("storage");
    assert!(whole.restore(Kept::Prevents).is_ok());
    let good = whole.state("backup");
    let orders: [Order; 3] = [
        |place| place.undo().map(drop),
        |place| place.keep().map(drop),
        |place| place.restore_apart("apart").map(drop),
    ];
    for (number, order) in orders.into_iter().enumerate() {
        let folder = ["storage", "storage", "apart"][number];
        let expected = [&before, &good, &good][number];
        for looks in 0.. {
            let when = format!("order {number}, {looks} looks");
            let place = whole.again();
            place.disk.put(Fault::BlindOnce(looks));
            let done = order(&place);
            let has_failed = place.disk.failed();
            place.disk.put(Fault::None);
            if done.is_err() {
                let again = order(&place);
                // What it did before it failed may be all that was asked.
                let is_over = [RestoreFailure::NothingKept, RestoreFailure::NotEmpty];
                assert!(
                    again.is_ok() || again.is_err_and(|failure| is_over.contains(&failure)),
                    "{when}"
                );
            }
            assert!(place.state(folder) == *expected, "{when}");
            if !has_failed {
                assert!(done.is_ok() && looks > 5, "{when}");
                break;
            }
        }
    }
}

/// It is read twice, to be checked and to be copied, and the disk may give something else the second time.
#[test]
fn sto_4_10_a_backup_that_changes_while_it_is_restored_never_comes_in() {
    let mut refused = 0;
    let whole = gone_on();
    for calls in (0..).step_by(7) {
        let place = whole.again();
        let [before, good] = ["storage", "backup"].map(|folder| place.state(folder));
        let mut changed = good[TALK].clone();
        changed[70] ^= 1;
        let (disk, there) = (place.disk.clone(), place.at(&format!("backup/{TALK}")));
        let act = Box::new(move || disk.write(&there, changed));
        let disk = Meanwhile::new(place.disk.clone(), calls, act);
        let order = RestoreOrder {
            source: place.at("backup"),
            key: &key(KEY),
            place: place.storage(),
        };
        let restored = restore(&order, outside(disk.clone()));
        let now = place.state("storage");
        if restored.is_ok() {
            assert!(now == good, "{calls} calls");
        } else {
            assert!(
                now == before && !place.has("storage/restoring"),
                "{calls} calls"
            );
            let expected = VerifyFailure::Damaged(vec![path(TALK)]);
            assert_eq!(restored, Err(RestoreFailure::Backup(expected)));
            refused += 1;
        }
        if !disk.has_acted() {
            break;
        }
    }
    assert!(refused > 10, "{refused}");
}

/// A whole folder that was never whole in the first level: a state that was no longer kept, whose deletion was cut.
#[test]
fn sto_1_4_a_folder_that_was_never_whole_goes_at_the_next_start() {
    let mut cuts = 0;
    let whole = gone_on();
    for calls in 0.. {
        let place = whole.again();
        drop(place.restore(Kept::Prevents).unwrap());
        let kept = place.state("storage/replaced");
        place.disk.put(Fault::Cut(calls));
        let is_done = place.keep().is_ok();
        for left in super::forgetful::Left::ALL {
            let disk = place.disk.after_a_cut(left);
            let opened = open_as(&place.at("storage"), disk.clone(), KEY, NEXT_YEAR).unwrap();
            let when = format!("{calls} calls, {left:?}");
            assert_eq!(opened.closed, [], "{when}");
            let names = names_on(&disk, &place.at("storage"));
            assert!(
                !names.iter().any(|name| name.starts_with(".tmp-")),
                "{when}"
            );
            // There is never half of one.
            if names.iter().any(|name| name == "replaced") {
                assert!(!is_done);
                let there = super::state::state_on(&disk, &place.at("storage/replaced"));
                assert!(there == kept, "{when}");
                cuts += 1;
            }
        }
        if is_done {
            break;
        }
    }
    assert!(cuts > 5);
}

/// The bench `load` measures the time. What each object asks of the disk is the same with many as with few.
#[test]
fn ops_3_2_what_an_object_costs_does_not_grow_with_how_many_there_are() {
    let mut costs = Vec::new();
    for count in [10, 20, 40] {
        let place = Place::empty();
        let store = place.open_at(NEXT_YEAR);
        for number in 0..count {
            let owner = Owner::Person(ana(Some(&format!("c{number:02}"))));
            written(&store, &format!("c{number:02}"), 0, &owner, SAID);
            super::owned::kept(&store, &format!("c{number:02}"), &owner);
        }
        drop(store);
        place.disk.put(Fault::AnyOnce(usize::MAX));
        assert!(place.back_up(Damage::Stops).is_ok());
        drop(place.restore_apart("apart").unwrap());
        let Fault::AnyOnce(left) = place.disk.fault() else {
            panic!("nothing failed")
        };
        costs.push(usize::MAX.saturating_sub(left));
    }
    let [ten, twenty, forty] = costs[..] else {
        panic!("{costs:?}")
    };
    let of_ten = twenty.saturating_sub(ten);
    assert_eq!(forty.saturating_sub(twenty), of_ten.saturating_mul(2));
    // Three files each, that are read twice and written twice, each in its folder.
    assert!(of_ten < 2_000, "{costs:?}");
}
