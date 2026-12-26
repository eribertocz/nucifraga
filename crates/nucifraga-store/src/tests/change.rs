//! The change of the installation key (FMT-5.4), cut after each write and each flush.

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use nucifraga_contracts::Hash;
use nucifraga_ports::{NoRandomness, Owner, Randomness, Store};

use super::forgetful::{Fault, ForgetfulDisk, Left};
use super::invented::{Chance, KEY, Scratch, key, paths, paths_on};
use super::owned::{SAID, TODAY, ana, append, open_as, said, talk, written};
use crate::keys::{self, StoredKey, Wrapper};
use crate::layout::{self, path};
use crate::summed::{content, summed};
use crate::{
    ChangeFailure, Damage, Disk, KeyChange, OpenFailure, SystemDisk, SystemRandomness, change_key,
};

const NEW: u8 = 0xe1;
const ANOTHER: u8 = 0x3c;
const NEXT_YEAR: &str = "2027-12-23T10:00:00.000Z";

/// Of the first level, in the storage of these tests.
const FIRST_LEVEL: [&str; 5] = [
    "keys/_/company-1798020000",
    "keys/_/company-1829556000",
    "keys/_/names",
    "keys/ana/person-1798020000",
    "keys/ana/person-1829556000",
];

const STREAMS: [&str; 4] = ["company", "words", "c1", "c2"];

/// A folder with the file of the new key and a storage of two years, with a conversation that was deleted.
fn before() -> Scratch {
    let scratch = Scratch::new();
    let disk = quick(scratch.path());
    disk.write(&scratch.path().join("new.key"), file(NEW));
    let storage = scratch.path().join("storage");
    // For the lock, which is of the true system.
    fs::create_dir(&storage).unwrap();
    for (now, number) in [(TODAY, 0), (NEXT_YEAR, 1)] {
        let store = open_as(&storage, disk.clone(), KEY, now).unwrap().directory;
        written(&store, "company", number, &Owner::Company, SAID);
        written(&store, "words", number, &Owner::Person(ana(None)), SAID);
        written(&store, "c1", number, &talk(), SAID);
        if number == 0 {
            written(&store, "c2", 0, &Owner::Person(ana(Some("c2"))), SAID);
            store.destroy(&ana(Some("c2"))).unwrap();
        }
    }
    disk.copied()
}

/// What a folder holds, in a disk that flushes nothing: a true flush is most of what these tests would take.
fn quick(folder: &Path) -> ForgetfulDisk {
    ForgetfulDisk::over(folder, Fault::None)
}

fn file(byte: u8) -> String {
    format!("{byte:02x}").repeat(32)
}

fn change(folder: &Path, disk: impl Disk + 'static, to: u8) -> Result<(), ChangeFailure> {
    change_from(folder, disk, [KEY, to], Damage::Stops)
}

fn change_from(
    folder: &Path,
    disk: impl Disk + 'static,
    [from, to]: [u8; 2],
    damage: Damage,
) -> Result<(), ChangeFailure> {
    let change = KeyChange {
        storage: folder.join("storage"),
        from: &key(from),
        to: &key(to),
        file: &folder.join("new.key"),
        damage,
    };
    change_key(&change, Box::new(disk), Box::new(Chance))
}

fn opens(folder: &Path, byte: u8) -> Result<(), OpenFailure> {
    opens_on(&quick(folder), folder, byte)
}

fn opens_on(disk: &ForgetfulDisk, folder: &Path, byte: u8) -> Result<(), OpenFailure> {
    open_as(&folder.join("storage"), disk.clone(), byte, NEXT_YEAR).map(drop)
}

/// Everything that was kept opens with this key, and what was destroyed stays so.
fn everything_opens(folder: &Path, byte: u8, when: &str) {
    everything_opens_on(&quick(folder), folder, byte, when);
}

fn everything_opens_on(disk: &ForgetfulDisk, folder: &Path, byte: u8, when: &str) {
    let store = open_as(&folder.join("storage"), disk.clone(), byte, NEXT_YEAR);
    let store = store
        .unwrap_or_else(|failure| panic!("{when}: {failure:?}"))
        .directory;
    let text = || Some(SAID.to_owned());
    for id in STREAMS {
        let expected = match id {
            "c2" => vec![None],
            _ => vec![text(), text()],
        };
        assert_eq!(said(&store, id).unwrap(), expected, "{when}: {id}");
    }
}

/// No file of a key opens with the one of before, whatever its name is.
fn nothing_opens(folder: &Path, byte: u8, when: &str) {
    nothing_opens_on(&quick(folder), folder, byte, when);
}

fn nothing_opens_on(disk: &ForgetfulDisk, folder: &Path, byte: u8, when: &str) {
    let keys = folder.join("storage/keys");
    for name in paths_on(disk, &keys) {
        let object = disk.read(&keys.join(&name)).unwrap();
        for path in FIRST_LEVEL {
            assert!(!is_opened_by(&object, path, byte), "{when}: {name}");
        }
    }
    let refused = Err(OpenFailure::Key);
    assert_eq!(opens_on(disk, folder, byte), refused, "{when}");
}

/// Whether the installation key opens the one that has this path.
fn is_opened(disk: &dyn Disk, folder: &Path, path: &str, byte: u8) -> bool {
    let place = folder.join("storage").join(path);
    is_opened_by(&disk.read(&place).unwrap(), path, byte)
}

fn is_opened_by(object: &[u8], path: &str, byte: u8) -> bool {
    let (folder, name) = path.rsplit_once('/').unwrap();
    let path = layout::key(folder, name).unwrap();
    match keys::stored(object) {
        Some(StoredKey::Wrapped(wrapped)) => {
            wrapped.by == Wrapper::Installation && wrapped.open(&path, &key(byte).0).is_some()
        }
        _ => false,
    }
}

/// All the files that are not of the reserve nor the one whose lock is taken, with what they hold.
fn content_of(folder: &Path) -> BTreeMap<String, Vec<u8>> {
    content_on(&SystemDisk, folder)
}

fn content_on(disk: &dyn Disk, folder: &Path) -> BTreeMap<String, Vec<u8>> {
    let storage = folder.join("storage");
    let files = paths_on(disk, &storage).into_iter();
    let files = files.filter(|path| !path.starts_with("reserve/") && path != "copying");
    files
        .map(|path| (path.clone(), disk.read(&storage.join(path)).unwrap()))
        .collect()
}

/// The start does not go on with a change that is half done, whichever the key is.
fn is_told_half_done(disk: &ForgetfulDisk, folder: &Path, when: &str) {
    // Before opening, because a start that took it away would be wrong.
    let is_half_done = disk.look(&folder.join("storage/changing")).is_ok();
    let opened = [KEY, NEW].map(|byte| opens_on(disk, folder, byte));
    if is_half_done {
        let half_done = Err(OpenFailure::KeyHalfChanged);
        assert_eq!(opened, [half_done.clone(), half_done], "{when}");
    } else {
        assert!(opened.contains(&Ok(())), "{when}");
    }
}

#[test]
fn sto_3_4_the_change_writes_only_the_keys_of_the_first_level() {
    let scratch = before();
    let earlier = content_of(scratch.path());
    assert_eq!(change(scratch.path(), SystemDisk, NEW), Ok(()));
    let later = content_of(scratch.path());
    assert!(earlier.keys().eq(later.keys()));
    let changed = later
        .iter()
        .filter(|(path, content)| earlier[*path] != **content);
    let changed: Vec<&str> = changed.map(|(path, _)| path.as_str()).collect();
    assert_eq!(changed, FIRST_LEVEL);
    // The instant in which each one was born stays.
    for key in FIRST_LEVEL {
        let line = |object: &[u8]| {
            let line = content(object).unwrap().split(|byte| *byte == b'\n').next();
            line.unwrap().to_vec()
        };
        assert_eq!(line(&later[key]), line(&earlier[key]));
    }
    everything_opens(scratch.path(), NEW, "changed");
    nothing_opens(scratch.path(), KEY, "changed");
}

#[test]
fn sto_3_2_the_year_of_a_key_is_counted_from_its_birth_also_after_a_change() {
    let scratch = before();
    change(scratch.path(), SystemDisk, NEW).unwrap();
    let storage = scratch.path().join("storage");
    let company = || {
        let names = paths(&storage.join("keys/_")).into_iter();
        names.filter(|name| name.starts_with("company-")).count()
    };
    for (day, expected) in [("2028-12-22", 2), ("2028-12-23", 3)] {
        let now = format!("{day}T10:00:00.000Z");
        let store = open_as(&storage, SystemDisk, NEW, &now).unwrap().directory;
        let after = i64::try_from(said(&store, "company").unwrap().len()).unwrap();
        written(&store, "company", after, &Owner::Company, "later");
        assert_eq!(company(), expected, "{day}");
    }
}

#[test]
fn fmt_5_4_a_change_that_was_cut_in_any_call_is_ended_by_the_same_one() {
    let mut half_done = 0;
    let scratch = before();
    let before = quick(scratch.path());
    for calls in 0.. {
        let disk = before.after_a_cut(Left::Everything);
        disk.put(Fault::Cut(calls));
        let ended = change(scratch.path(), disk.clone(), NEW).is_ok();
        for left in Left::ALL {
            let found = disk.after_a_cut(left);
            let when = format!("{calls} calls, {left:?}");
            is_told_half_done(&found, scratch.path(), &when);
            let changing = scratch.path().join("storage/changing");
            half_done += usize::from(found.look(&changing).is_ok());
            if ended {
                everything_opens_on(&found, scratch.path(), NEW, &when);
            } else {
                let again = change(scratch.path(), found.clone(), NEW);
                assert_eq!(again, Ok(()), "{when}");
            }
            everything_opens_on(&found, scratch.path(), NEW, &when);
            nothing_opens_on(&found, scratch.path(), KEY, &when);
        }
        if ended {
            assert!(half_done > 20);
            return;
        }
    }
}

/// The process is killed and what it left is seen and not on disk. The next one ends the change, or is cut too.
#[test]
fn fmt_5_4_a_change_that_goes_on_after_a_killed_process_believes_nothing_that_is_not_on_disk() {
    let scratch = before();
    let before = quick(scratch.path());
    for calls in 0.. {
        for again in 0.. {
            let disk = before.after_a_cut(Left::Everything);
            disk.put(Fault::Cut(calls));
            if change(scratch.path(), disk.clone(), NEW).is_ok() {
                return;
            }
            // The cuts of the second one are met in turns by those of the first.
            disk.put(Fault::Cut(again * 4 + calls % 4));
            let ended = change(scratch.path(), disk.clone(), NEW).is_ok();
            let found = disk.after_a_cut(Left::Nothing);
            let when = format!("{calls} calls and {again}");
            is_told_half_done(&found, scratch.path(), &when);
            if !ended {
                let again = change(scratch.path(), found.clone(), NEW);
                assert_eq!(again, Ok(()), "{when}");
            }
            everything_opens_on(&found, scratch.path(), NEW, &when);
            if ended {
                break;
            }
        }
    }
}

/// Neither a call that only reads nor one that writes. What was said that ended, ended.
#[test]
fn eng_1_4_a_change_whose_disk_fails_once_is_ended_by_the_same_one() {
    let scratch = before();
    let before = quick(scratch.path());
    for calls in 0.. {
        let disk = before.after_a_cut(Left::Everything);
        disk.put(Fault::AnyOnce(calls));
        let answer = change(scratch.path(), disk.clone(), NEW);
        let when = format!("{calls} calls: {answer:?}");
        assert!(
            !matches!(
                answer,
                Err(ChangeFailure::Damaged(_) | ChangeFailure::Storage(OpenFailure::Damaged(_)))
            ),
            "{when}"
        );
        let has_failed = disk.failed();
        disk.put(Fault::None);
        if answer.is_err() {
            is_told_half_done(&disk, scratch.path(), &when);
            assert_eq!(change(scratch.path(), disk.clone(), NEW), Ok(()), "{when}");
        }
        everything_opens_on(&disk, scratch.path(), NEW, &when);
        nothing_opens_on(&disk, scratch.path(), KEY, &when);
        if !has_failed {
            assert!(calls > 50, "{calls} calls");
            return;
        }
    }
}

#[test]
fn fmt_5_4_a_full_disk_is_told_as_such_and_the_same_change_goes_on() {
    let scratch = before();
    let disk = quick(scratch.path());
    let mut told = 0;
    for calls in 0.. {
        disk.put(Fault::Once(calls, ErrorKind::StorageFull));
        let answer = change(scratch.path(), disk.clone(), NEW);
        disk.put(Fault::None);
        let left = paths_on(&disk, scratch.path());
        assert!(!left.iter().any(|path| path.contains(".tmp-")), "{left:?}");
        match answer {
            Ok(()) => break,
            Err(ChangeFailure::Full) => told += 1,
            // Before the first write.
            Err(answer) => assert!(told == 0 && calls < 3, "{calls} calls: {answer:?}"),
        }
    }
    assert!(told > 10);
    everything_opens_on(&disk, scratch.path(), NEW, "after a full disk");
}

/// Without it, a cut would leave a storage that nobody opens.
#[test]
fn fmt_5_4_the_file_of_the_new_key_is_on_disk_before_any_key_changes() {
    let scratch = before();
    let new = scratch.path().join("new.key");
    fs::remove_file(&new).unwrap();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
    drop(disk.create(&new, file(NEW).as_bytes()).unwrap());
    let lost = disk.after_a_cut(Left::Nothing);
    assert!(lost.look(&new).is_err());
    assert_eq!(change(scratch.path(), disk.clone(), NEW), Ok(()));
    let found = disk.after_a_cut(Left::Nothing);
    let kept = found.read(&new).unwrap();
    assert_eq!(kept, file(NEW).as_bytes());
    // One that cannot be flushed changes nothing.
    let scratch = before();
    let earlier = content_of(scratch.path());
    let disk = ForgetfulDisk::over(scratch.path(), Fault::Denied("new.key"));
    assert_eq!(
        change(scratch.path(), disk.clone(), NEW),
        Err(ChangeFailure::File)
    );
    disk.put(Fault::None);
    assert_eq!(content_on(&disk, scratch.path()), earlier);
}

/// In the line of what wraps it, and in the rest.
#[test]
fn fmt_5_4_any_byte_changed_in_a_key_stops_the_change_and_nothing_is_written() {
    let scratch = before();
    for (path, is_essential) in [
        ("keys/_/names", true),
        ("keys/_/company-1829556000", true),
        ("keys/_/company-1798020000", false),
        ("keys/ana/person-1798020000", false),
        ("keys/ana/c1", false),
        ("keys/ana/c2", false),
    ] {
        let place = scratch.path().join("storage").join(path);
        let whole = fs::read(&place).unwrap();
        for at in 0..whole.len() {
            let mut changed = whole.clone();
            changed[at] ^= 1;
            fs::write(&place, changed).unwrap();
            let earlier = content_of(scratch.path());
            let expected = if is_essential {
                ChangeFailure::Storage(OpenFailure::Damaged(layout::path(path)))
            } else {
                ChangeFailure::Damaged(vec![layout::path(path)])
            };
            let answer = change(scratch.path(), SystemDisk, NEW);
            assert_eq!(answer, Err(expected), "{path}, {at}");
            assert!(content_of(scratch.path()) == earlier);
        }
        fs::write(&place, whole).unwrap();
    }
    everything_opens(scratch.path(), KEY, "nothing changed");
}

#[test]
fn fmt_5_4_with_damage_the_others_change_and_what_is_damaged_stays() {
    let stays = |path: &str| {
        let scratch = before();
        let place = scratch.path().join("storage").join(path);
        fs::write(&place, "half").unwrap();
        let answer = change_from(scratch.path(), SystemDisk, [KEY, NEW], Damage::Stays);
        (scratch, place, answer)
    };
    for path in [
        "keys/_/company-1798020000",
        "keys/ana/person-1798020000",
        "keys/ana/c1",
    ] {
        let (scratch, place, answer) = stays(path);
        assert_eq!(answer, Ok(()), "{path}");
        assert_eq!(fs::read(place).unwrap(), b"half");
        assert_eq!(opens(scratch.path(), NEW), Ok(()));
        nothing_opens(scratch.path(), KEY, path);
    }
    // Without these nothing works, and the option does not help.
    for path in ["keys/_/names", "keys/_/company-1829556000"] {
        let (_, _, answer) = stays(path);
        let expected = ChangeFailure::Storage(OpenFailure::Damaged(layout::path(path)));
        assert_eq!(answer, Err(expected));
    }
}

#[test]
fn fmt_5_4_a_key_that_is_not_there_or_is_something_else_stops_the_change() {
    for (missing, told) in [
        ("keys/_/names", "keys/_/names"),
        ("keys/_/company-1798020000", "keys/_/company"),
    ] {
        let scratch = Scratch::new();
        drop(open_as(&scratch.path().join("storage"), SystemDisk, KEY, TODAY).unwrap());
        fs::write(scratch.path().join("new.key"), file(NEW)).unwrap();
        fs::remove_file(scratch.path().join("storage").join(missing)).unwrap();
        let expected = ChangeFailure::Storage(OpenFailure::Damaged(path(told)));
        assert_eq!(change(scratch.path(), SystemDisk, NEW), Err(expected));
    }
    let scratch = before();
    let place = scratch.path().join("storage/keys/bob");
    fs::write(&place, "a file in the place of a folder").unwrap();
    let expected = ChangeFailure::Damaged(vec![path("keys/bob")]);
    assert_eq!(change(scratch.path(), SystemDisk, NEW), Err(expected));
    let answer = change_from(scratch.path(), SystemDisk, [KEY, NEW], Damage::Stays);
    assert_eq!(answer, Ok(()));
    everything_opens(scratch.path(), NEW, "with a strange owner");
}

#[test]
fn fmt_5_4_with_another_key_in_storage_key_nothing_is_touched() {
    let scratch = before();
    let earlier = content_of(scratch.path());
    let answer = change_from(scratch.path(), SystemDisk, [ANOTHER, NEW], Damage::Stops);
    assert_eq!(answer, Err(ChangeFailure::Storage(OpenFailure::Key)));
    assert!(content_of(scratch.path()) == earlier);
}

/// A change that is cut with some keys changed.
fn half_done() -> Scratch {
    let scratch = before();
    let cut_after = |calls| {
        let disk = ForgetfulDisk::over(scratch.path(), Fault::Cut(calls));
        change(scratch.path(), disk.clone(), NEW).unwrap_err();
        disk.put(Fault::None);
        let changed = FIRST_LEVEL
            .iter()
            .filter(|path| is_opened(&disk, scratch.path(), path, NEW));
        (changed.count() == 2).then(|| disk.copied())
    };
    (0..).find_map(cut_after).unwrap()
}

#[test]
fn fmt_5_4_a_change_half_done_admits_only_the_same_new_key() {
    let scratch = half_done();
    let earlier = content_of(scratch.path());
    let refused = |keys, expected| {
        for damage in [Damage::Stops, Damage::Stays] {
            let answer = change_from(scratch.path(), SystemDisk, keys, damage);
            assert_eq!(answer.as_ref(), Err(&expected), "{keys:?}");
            assert!(content_of(scratch.path()) == earlier, "{keys:?}");
        }
    };
    refused([KEY, ANOTHER], ChangeFailure::AnotherChange);
    // Whoever has already written the new one in `storage.key`.
    refused(
        [NEW, NEW],
        ChangeFailure::Storage(OpenFailure::KeyHalfChanged),
    );
    refused(
        [ANOTHER, NEW],
        ChangeFailure::Storage(OpenFailure::KeyHalfChanged),
    );
    refused([NEW, ANOTHER], ChangeFailure::AnotherChange);
    assert_eq!(change(scratch.path(), SystemDisk, NEW), Ok(()));
    everything_opens(scratch.path(), NEW, "ended");
}

/// Every byte of `changing`, and anything else in its place: each key opens with one of the two, so the change ends.
#[test]
fn fmt_5_4_a_damaged_changing_never_prevents_ending_the_change() {
    let scratch = half_done();
    let half_done = quick(scratch.path());
    let changing = scratch.path().join("storage/changing");
    let whole = half_done.read(&changing).unwrap();
    assert_eq!(whole.len(), 130);
    let mut contents: Vec<Vec<u8>> = (0..whole.len())
        .map(|at| {
            let mut changed = whole.clone();
            changed[at] ^= 1;
            changed
        })
        .collect();
    contents.extend([Vec::new(), b"of somebody".to_vec(), vec![b'a'; 5000]]);
    for content in contents {
        let disk = half_done.after_a_cut(Left::Everything);
        disk.write(&changing, content);
        assert_eq!(change(scratch.path(), disk.clone(), NEW), Ok(()));
        assert!(disk.look(&changing).is_err());
        everything_opens_on(&disk, scratch.path(), NEW, "ended");
    }
}

/// The installation key is the right one, and only the key with which everything new is written is of another place.
#[test]
fn fmt_5_4_the_key_in_use_of_the_company_that_alone_does_not_open_is_named() {
    let scratch = before();
    let keys = scratch.path().join("storage/keys/_");
    fs::copy(keys.join("names"), keys.join("company-1829556000")).unwrap();
    let earlier = content_of(scratch.path());
    for damage in [Damage::Stops, Damage::Stays] {
        let answer = change_from(scratch.path(), SystemDisk, [KEY, NEW], damage);
        let one = OpenFailure::OneKey(path("keys/_/company-1829556000"));
        assert_eq!(answer, Err(ChangeFailure::Storage(one)));
        // With another installation key none opens, and it is the one that is wrong.
        let answer = change_from(scratch.path(), SystemDisk, [ANOTHER, NEW], damage);
        assert_eq!(answer, Err(ChangeFailure::Storage(OpenFailure::Key)));
    }
    assert!(content_of(scratch.path()) == earlier);
}

/// The start refuses them too, and nothing would open after the change.
#[test]
fn fmt_5_4_the_keys_that_everything_needs_are_damaged_if_the_installation_key_does_not_wrap_them() {
    let destroyed = summed(b"destroyed 2026-12-23T10:00:00.000Z\n");
    for key in ["keys/_/names", "keys/_/company-1829556000"] {
        for is_destroyed in [true, false] {
            let scratch = before();
            let storage = scratch.path().join("storage");
            // One that is sound, and that a key of a person wraps.
            let other = fs::read(storage.join("keys/ana/c1")).unwrap();
            let content = if is_destroyed { &destroyed } else { &other };
            fs::write(storage.join(key), content).unwrap();
            let earlier = content_of(scratch.path());
            for damage in [Damage::Stops, Damage::Stays] {
                let answer = change_from(scratch.path(), SystemDisk, [KEY, NEW], damage);
                let expected = ChangeFailure::Storage(OpenFailure::Damaged(path(key)));
                assert_eq!(answer, Err(expected), "{key}");
            }
            assert!(content_of(scratch.path()) == earlier);
        }
    }
}

/// `person-1` as it was before a change to `NEW`, put back in a storage that has already changed.
fn with_a_key_of_before() -> Scratch {
    let scratch = before();
    let place = scratch.path().join("storage/keys/ana/person-1798020000");
    let earlier = fs::read(&place).unwrap();
    change(scratch.path(), SystemDisk, NEW).unwrap();
    fs::write(place, earlier).unwrap();
    scratch
}

#[test]
fn fmt_5_4_a_sound_key_that_does_not_open_counts_as_damaged_if_the_others_do() {
    let scratch = with_a_key_of_before();
    let person = "keys/ana/person-1798020000";
    let earlier = content_of(scratch.path());
    let disk = quick(scratch.path());
    let to_another = |damage| change_from(scratch.path(), disk.clone(), [NEW, ANOTHER], damage);
    let expected = Err(ChangeFailure::Damaged(vec![path(person)]));
    assert_eq!(to_another(Damage::Stops), expected);
    assert!(content_on(&disk, scratch.path()) == earlier);
    // A change that began with the option and was cut ends with it, and without it is told as what it is.
    let cut = |calls: usize| {
        disk.put(Fault::Cut(calls));
        to_another(Damage::Stays).unwrap_err();
        disk.put(Fault::None);
        let changing = scratch.path().join("storage/changing");
        disk.look(&changing).is_ok()
    };
    assert!((0..).any(cut));
    let half_done = Err(ChangeFailure::Storage(OpenFailure::KeyHalfChanged));
    assert_eq!(to_another(Damage::Stops), half_done);
    let another = change_from(scratch.path(), disk.clone(), [NEW, KEY], Damage::Stays);
    assert_eq!(another, Ok(()), "every key opens with one of these two");
    let scratch = with_a_key_of_before();
    let earlier = content_of(scratch.path());
    let answer = change_from(scratch.path(), SystemDisk, [NEW, ANOTHER], Damage::Stays);
    assert_eq!(answer, Ok(()));
    let later = content_of(scratch.path());
    assert!(later[person] == earlier[person]);
    assert_eq!(opens(scratch.path(), ANOTHER), Ok(()));
}

/// The first keys are already changed and those of the persons are not: they are not damaged, and leaving them as they are
/// would close what they closed.
#[test]
fn fmt_5_4_whoever_puts_the_new_key_too_early_is_told_that_the_change_is_half_done() {
    let before = before();
    let changed = |disk: &ForgetfulDisk| {
        let keys = FIRST_LEVEL
            .iter()
            .filter(|key| is_opened(disk, before.path(), key, NEW));
        keys.count()
    };
    let cut_after = |calls| {
        let disk = ForgetfulDisk::over(before.path(), Fault::Cut(calls));
        change(before.path(), disk.clone(), NEW).unwrap_err();
        disk.put(Fault::None);
        (changed(&disk) == 3).then(|| disk.copied())
    };
    let scratch = (0..).find_map(cut_after).unwrap();
    let earlier = content_of(scratch.path());
    let half_done = ChangeFailure::Storage(OpenFailure::KeyHalfChanged);
    // Neither with the new one, nor with a third one.
    for from in [NEW, ANOTHER] {
        for damage in [Damage::Stops, Damage::Stays] {
            let answer = change_from(scratch.path(), SystemDisk, [from, NEW], damage);
            assert_eq!(answer.as_ref(), Err(&half_done));
        }
    }
    for damage in [Damage::Stops, Damage::Stays] {
        let answer = change_from(scratch.path(), SystemDisk, [NEW, ANOTHER], damage);
        assert_eq!(answer, Err(ChangeFailure::AnotherChange));
    }
    assert!(content_of(scratch.path()) == earlier);
    assert_eq!(change(scratch.path(), SystemDisk, NEW), Ok(()));
    everything_opens(scratch.path(), NEW, "ended");
}

/// The file that the link names, and the folder where it really is.
#[cfg(unix)]
#[test]
fn fmt_5_4_the_file_of_the_new_key_is_on_disk_also_through_links() {
    use std::os::unix::fs::symlink;
    let scratch = before();
    let new = scratch.path().join("new.key");
    let [real, second] = ["real", "second"].map(|name| scratch.path().join(name));
    fs::remove_file(&new).unwrap();
    for folder in [&real, &second] {
        fs::create_dir(folder).unwrap();
    }
    let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
    let place = real.join("kept.key");
    drop(disk.create(&place, file(NEW).as_bytes()).unwrap());
    symlink(&place, second.join("link.key")).unwrap();
    symlink("second/link.key", &new).unwrap();
    assert_eq!(change(scratch.path(), disk.clone(), NEW), Ok(()));
    let found = disk.after_a_cut(Left::Nothing);
    assert_eq!(found.read(&place).unwrap(), file(NEW).as_bytes());
    // Whatever the disk does not say of the links is not taken for their end.
    for looks in 0.. {
        // What a cut would bring back, if the new one is not on disk.
        let disk = found.after_a_cut(Left::Nothing);
        disk.write(&place, "");
        disk.remove(&place).unwrap();
        drop(disk.create(&place, file(NEW).as_bytes()).unwrap());
        disk.put(Fault::BlindOnce(looks));
        let is_changed = change(scratch.path(), disk.clone(), NEW).is_ok();
        let found = disk.after_a_cut(Left::Nothing);
        let is_kept = found
            .read(&place)
            .is_ok_and(|kept| kept == file(NEW).as_bytes());
        assert!(!is_changed || is_kept, "{looks}");
        if !disk.failed() {
            break;
        }
    }
    // One that leads to itself is not followed for ever.
    fs::remove_file(&new).unwrap();
    symlink(&new, &new).unwrap();
    let answer = change(scratch.path(), SystemDisk, NEW);
    assert_eq!(answer, Err(ChangeFailure::File));
}

/// Until it ends, and then it is one more change.
#[test]
fn fmt_5_4_a_change_half_done_is_not_undone_by_its_contrary() {
    let scratch = half_done();
    let earlier = content_of(scratch.path());
    for damage in [Damage::Stops, Damage::Stays] {
        let answer = change_from(scratch.path(), SystemDisk, [NEW, KEY], damage);
        assert_eq!(answer, Err(ChangeFailure::AnotherChange));
    }
    assert!(content_of(scratch.path()) == earlier);
    assert_eq!(change(scratch.path(), SystemDisk, NEW), Ok(()));
    let answer = change_from(scratch.path(), SystemDisk, [NEW, KEY], Damage::Stops);
    assert_eq!(answer, Ok(()));
    everything_opens(scratch.path(), KEY, "back");
}

/// Then nothing of the first one was done, and `changing` is of the second.
#[test]
fn fmt_5_4_another_change_is_admitted_while_every_key_opens_with_the_one_of_before() {
    let scratch = before();
    let changing = scratch.path().join("storage/changing");
    let line = |byte: u8| format!("{}\n", Hash::of_bytes(&[byte; 32]).as_str());
    // The new key and the old one.
    let mark = |byte: u8| format!("{}{}", line(byte), line(KEY));
    fs::write(&changing, mark(ANOTHER)).unwrap();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
    // Until the first key.
    let calls = (0..).find(|calls| {
        disk.put(Fault::Cut(*calls));
        change(scratch.path(), disk.clone(), NEW).unwrap_err();
        disk.put(Fault::None);
        disk.read(&changing).unwrap() == mark(NEW).as_bytes()
    });
    assert!(calls.is_some());
    assert_eq!(change(scratch.path(), disk.clone(), NEW), Ok(()));
    everything_opens_on(&disk, scratch.path(), NEW, "the second one");
}

/// It is what the administrator does if they do not know whether it ended.
#[test]
fn fmt_5_4_a_change_that_ended_may_be_repeated() {
    let scratch = before();
    for keys in [[KEY, NEW], [KEY, NEW], [NEW, NEW]] {
        let answer = change_from(scratch.path(), SystemDisk, keys, Damage::Stops);
        assert_eq!(answer, Ok(()), "{keys:?}");
        everything_opens(scratch.path(), NEW, "repeated");
    }
}

#[test]
fn fmt_5_4_the_change_asks_for_a_storage_that_nobody_uses() {
    let scratch = before();
    let storage = scratch.path().join("storage");
    let store = open_as(&storage, SystemDisk, KEY, NEXT_YEAR)
        .unwrap()
        .directory;
    let locked = Err(ChangeFailure::Storage(OpenFailure::Locked));
    assert_eq!(change(scratch.path(), SystemDisk, NEW), locked);
    assert!(append(&store, "company", 2, &Owner::Company, "b").is_ok());
    drop(store);
    // Nor is one made where there is none.
    for (format, expected) in [
        (None, OpenFailure::Damaged(path("format"))),
        (Some("nucifraga 2\n"), OpenFailure::Newer),
    ] {
        let scratch = Scratch::new();
        let storage = scratch.path().join("storage");
        let missing = ChangeFailure::Storage(OpenFailure::Unavailable);
        assert_eq!(change(scratch.path(), SystemDisk, NEW), Err(missing));
        assert!(!storage.exists());
        fs::create_dir(&storage).unwrap();
        if let Some(format) = format {
            fs::write(storage.join("format"), format).unwrap();
        }
        let earlier = paths(&storage);
        let answer = change(scratch.path(), SystemDisk, NEW);
        assert_eq!(answer, Err(ChangeFailure::Storage(expected)));
        assert_eq!(paths(&storage), earlier);
    }
}

#[test]
fn sto_4_6_a_later_version_that_writes_before_the_lock_stops_the_change() {
    let scratch = before();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::NewerAtLock);
    let newer = Err(ChangeFailure::Storage(OpenFailure::Newer));
    assert_eq!(change(scratch.path(), disk.clone(), NEW), newer);
    let changing = scratch.path().join("storage/changing");
    assert!(disk.look(&changing).is_err());
}

/// Each time that the change asks for random bytes, somebody else tries to start.
struct Somebody {
    storage: PathBuf,
    /// Made before the change: on Windows nobody reads a file that is locked.
    disk: ForgetfulDisk,
}

impl Randomness for Somebody {
    fn fill(&self, bytes: &mut [u8]) -> Result<(), NoRandomness> {
        let opened = open_as(&self.storage, self.disk.clone(), KEY, NEXT_YEAR).map(drop);
        assert_eq!(opened, Err(OpenFailure::Locked));
        Chance.fill(bytes)
    }
}

#[test]
fn sto_1_9_nobody_starts_while_the_key_changes() {
    let scratch = before();
    let change = KeyChange {
        storage: scratch.path().join("storage"),
        from: &key(KEY),
        to: &key(NEW),
        file: &scratch.path().join("new.key"),
        damage: Damage::Stops,
    };
    let disk = quick(scratch.path());
    let somebody = Somebody {
        storage: change.storage.clone(),
        disk: disk.clone(),
    };
    let changed = change_key(&change, Box::new(disk), Box::new(somebody));
    assert_eq!(changed, Ok(()));
}

/// What a killed process left, which may be another name of a key of before.
#[test]
fn fmt_5_4_what_was_never_whole_does_not_keep_the_key_of_before() {
    let scratch = before();
    let folder = scratch.path().join("storage/keys/ana");
    fs::hard_link(folder.join("person-1798020000"), folder.join(".tmp-1")).unwrap();
    change(scratch.path(), SystemDisk, NEW).unwrap();
    assert!(!folder.join(".tmp-1").exists());
    nothing_opens(scratch.path(), KEY, "changed");
}

/// It may be another name of a key of before, and the change would say that it ended with that key still there.
#[test]
fn fmt_5_4_what_was_never_whole_and_is_not_taken_away_stops_the_change() {
    let scratch = before();
    for key in ["keys/_/company-1829556000", "keys/ana/person-1798020000"] {
        let disk = quick(scratch.path());
        let whole = scratch.path().join("storage").join(key);
        let unfinished = whole.with_file_name(".tmp-1");
        disk.write(&unfinished, disk.read(&whole).unwrap());
        let earlier = content_on(&disk, scratch.path());
        disk.put(Fault::Unreadable(".tmp-1"));
        let folder = key.rsplit_once('/').unwrap().0;
        let refused = OpenFailure::Refused(crate::layout::path(&format!("{folder}/.tmp-1")));
        let refused = ChangeFailure::Storage(refused);
        let answer = change(scratch.path(), disk.clone(), NEW);
        assert_eq!(answer, Err(refused), "{key}");
        disk.put(Fault::None);
        let later = content_on(&disk, scratch.path());
        assert!(later == earlier, "{key}: nothing was written");
        assert_eq!(change(scratch.path(), disk.clone(), NEW), Ok(()), "{key}");
        assert!(disk.look(&unfinished).is_err(), "{key}");
        everything_opens_on(&disk, scratch.path(), NEW, key);
        nothing_opens_on(&disk, scratch.path(), KEY, key);
    }
}

/// The product draws them, and the tests have others.
#[test]
fn fmt_5_1_with_the_random_bytes_of_the_system_everything_opens_too() {
    let scratch = before();
    let change = KeyChange {
        storage: scratch.path().join("storage"),
        from: &key(KEY),
        to: &key(NEW),
        file: &scratch.path().join("new.key"),
        damage: Damage::Stops,
    };
    let randomness = Box::new(SystemRandomness);
    assert_eq!(
        change_key(&change, Box::new(SystemDisk), randomness),
        Ok(())
    );
    everything_opens(scratch.path(), NEW, "changed");
}

/// The line of its sum is right, and it wraps nothing.
#[test]
fn fmt_5_4_a_key_with_another_form_is_damaged_also_here() {
    let scratch = before();
    let place = scratch.path().join("storage/keys/ana/person-1798020000");
    fs::write(place, summed(b"storage\n")).unwrap();
    let expected = ChangeFailure::Damaged(vec![path("keys/ana/person-1798020000")]);
    assert_eq!(change(scratch.path(), SystemDisk, NEW), Err(expected));
}
