//! The life of a key: when a new one begins (STO-3.2), how it is destroyed (FMT-5.8), and what the start asks of those
//! without which nothing works (FMT-5.4).

use std::fs;
use std::path::Path;

use nucifraga_contracts::Code;
use nucifraga_ports::{Appended, Content, Kept, Owner, PersonalKey, Store, StoreFailure};

use super::closed::link;
use super::forgetful::{Fault, ForgetfulDisk};
use super::invented::{KEY, Scratch, paths};
use super::owned::{
    SAID, TODAY, ana, append, blob, contents, keep, kept, open_as, open_on, said, talk, written,
};
use crate::layout::path;
use crate::summed::{content, summed};
use crate::{Directory, OpenFailure, SystemDisk};

const NEXT_YEAR: &str = "2027-12-23T10:00:00.000Z";

fn ana_herself() -> Owner {
    Owner::Person(ana(None))
}

fn open_at(storage: &Path, now: &str) -> Directory {
    open_as(storage, SystemDisk, KEY, now).unwrap().directory
}

fn damaged(key: &str) -> StoreFailure {
    StoreFailure::Damaged(path(key))
}

fn keys(storage: &Path) -> Vec<String> {
    paths(&storage.join("keys"))
}

/// What follows the line of the sum.
fn line_of(storage: &Path, key: &str) -> String {
    let object = fs::read(storage.join("keys").join(key)).unwrap();
    let content = content(&object).unwrap();
    let line = content.split(|byte| *byte == b'\n').next().unwrap();
    String::from_utf8(line.to_vec()).unwrap()
}

#[test]
fn sto_3_2_after_a_year_a_new_key_begins_and_what_the_old_one_closed_still_opens() {
    let scratch = Scratch::new();
    let owners = [("company", Owner::Company), ("words", ana_herself())];
    for (now, number) in [
        (TODAY, 0),
        ("2027-12-22T10:00:00.000Z", 1),
        (NEXT_YEAR, 2),
        ("2028-01-01T00:00:00.000Z", 3),
        ("2028-12-23T10:00:00.000Z", 4),
    ] {
        let store = open_at(scratch.path(), now);
        for (id, owner) in &owners {
            written(&store, id, number, owner, now);
        }
    }
    let expected = ["company", "person"].map(|series| {
        let folder = if series == "company" { "_" } else { "ana" };
        [1, 2, 3].map(|number| format!("{folder}/{series}-{number}"))
    });
    let made = keys(scratch.path());
    let made: Vec<_> = made.iter().filter(|key| *key != "_/names").collect();
    assert_eq!(made, expected.iter().flatten().collect::<Vec<_>>());
    assert_eq!(
        line_of(scratch.path(), "ana/person-2"),
        format!("storage {NEXT_YEAR}")
    );
    let store = open_at(scratch.path(), NEXT_YEAR);
    for (id, _) in &owners {
        let said = said(&store, id).unwrap();
        assert_eq!(said.len(), 5);
        assert!(said.iter().all(Option::is_some));
    }
}

/// The key of a conversation is not replaced, and a new one is wrapped by the one in use.
#[test]
fn sto_3_2_a_new_conversation_is_wrapped_by_the_key_in_use_of_its_person() {
    let scratch = Scratch::new();
    written(&open_at(scratch.path(), TODAY), "c1", 0, &talk(), SAID);
    let store = open_at(scratch.path(), NEXT_YEAR);
    written(&store, "c1", 1, &talk(), "more");
    let other = Owner::Person(ana(Some("c2")));
    written(&store, "c2", 0, &other, SAID);
    let by = |key: &str| line_of(scratch.path(), key);
    assert_eq!(by("ana/c1"), format!("keys/ana/person-1 {TODAY}"));
    assert_eq!(by("ana/c2"), format!("keys/ana/person-2 {NEXT_YEAR}"));
    assert_eq!(said(&store, "c1").unwrap().iter().flatten().count(), 2);
    // Without any other thing, that of the person takes them both.
    store.destroy(&ana(None)).unwrap();
    assert_eq!(said(&store, "c1").unwrap(), [None, None]);
    assert_eq!(said(&store, "c2").unwrap(), [None]);
}

#[test]
fn fmt_5_1_the_tenth_key_follows_the_ninth() {
    let scratch = Scratch::new();
    for year in 2026..2037 {
        let store = open_at(scratch.path(), &format!("{year}-12-23T10:00:00.000Z"));
        written(&store, "words", i64::from(year) - 2026, &ana_herself(), "a");
    }
    assert!(keys(scratch.path()).contains(&"ana/person-11".to_owned()));
}

#[test]
fn fmt_5_8_what_a_destroyed_key_closed_is_destroyed_and_not_damaged() {
    let scratch = Scratch::new();
    let store = open_on(scratch.path(), SystemDisk);
    written(&store, "c1", 0, &talk(), SAID);
    let name = kept(&store, "c1", &talk());
    let batch = scratch.path().join("streams/conversation/c1/000000000001");
    let before = fs::read(&batch).unwrap();
    store.destroy(&ana(Some("c1"))).unwrap();
    let marker = fs::read(scratch.path().join("keys/ana/c1")).unwrap();
    let expected = summed(format!("destroyed {TODAY}\n").as_bytes());
    assert_eq!(marker, expected);
    drop(store);
    for now in [TODAY, NEXT_YEAR] {
        let store = open_at(scratch.path(), now);
        assert_eq!(said(&store, "c1").unwrap(), [None]);
        let read = blob(&store, "c1", &name).unwrap();
        assert!(read == Some(Content::Destroyed));
        // Whoever comes late.
        let files = paths(scratch.path());
        assert_eq!(
            append(&store, "c1", 1, &talk(), "b"),
            Ok(Appended::KeyDestroyed)
        );
        assert_eq!(
            append(&store, "c2", 0, &talk(), "b"),
            Ok(Appended::KeyDestroyed)
        );
        assert_eq!(keep(&store, "c1", &talk()), Ok(Kept::KeyDestroyed));
        store.destroy(&ana(Some("c1"))).unwrap();
        assert_eq!(paths(scratch.path()), files);
    }
    // Nothing replaces it, and the chain stays.
    assert_eq!(
        fs::read(scratch.path().join("keys/ana/c1")).unwrap(),
        marker
    );
    assert_eq!(fs::read(&batch).unwrap(), before);
}

#[test]
fn fmt_5_8_a_person_who_comes_back_begins_with_the_next_number() {
    let scratch = Scratch::new();
    let store = open_on(scratch.path(), SystemDisk);
    written(&store, "words", 0, &ana_herself(), SAID);
    written(&store, "c1", 0, &talk(), SAID);
    store.destroy(&ana(None)).unwrap();
    written(&store, "words", 1, &ana_herself(), "back");
    let expected = ["ana/c1", "ana/person-1", "ana/person-2"];
    assert_eq!(keys(scratch.path())[2..], expected);
    for key in &expected[..2] {
        assert_eq!(line_of(scratch.path(), key), format!("destroyed {TODAY}"));
    }
    assert_eq!(
        said(&store, "words").unwrap(),
        [None, Some("back".to_owned())]
    );
    // Others are as they were.
    let bob = nucifraga_contracts::Identifier::ours("bob").unwrap();
    let other = PersonalKey::new(bob, None).unwrap();
    written(&store, "of-bob", 0, &Owner::Person(other.clone()), SAID);
    store.destroy(&ana(None)).unwrap();
    assert_eq!(said(&store, "of-bob").unwrap(), [Some(SAID.to_owned())]);
}

/// 48 hours later it is taken away, and from then on that it is not there means the same.
#[test]
fn fmt_5_8_a_key_of_a_thing_that_is_not_there_was_destroyed() {
    let scratch = Scratch::new();
    let store = open_on(scratch.path(), SystemDisk);
    written(&store, "c1", 0, &talk(), SAID);
    fs::remove_file(scratch.path().join("keys/ana/c1")).unwrap();
    assert_eq!(said(&store, "c1").unwrap(), [None]);
}

/// Nobody ever takes away one of these.
#[test]
fn fmt_5_8_a_key_of_the_company_or_of_a_person_that_is_not_there_is_damage() {
    let scratch = Scratch::new();
    let store = open_on(scratch.path(), SystemDisk);
    for (id, owner, key) in [
        ("company", Owner::Company, "keys/_/company-1"),
        ("words", ana_herself(), "keys/ana/person-1"),
    ] {
        written(&store, id, 0, &owner, SAID);
        let name = kept(&store, id, &owner);
        fs::remove_file(scratch.path().join(key)).unwrap();
        assert_eq!(said(&store, id), Err(damaged(key)));
        let read = blob(&store, id, &name).unwrap();
        assert!(read == Some(Content::Damaged(path(key))));
    }
    let missing = Err(damaged("keys/_/company-1"));
    assert_eq!(append(&store, "company", 1, &Owner::Company, "b"), missing);
}

/// The file is put back from a backup, with the service stopped, and nothing of before nor of after is lost.
#[test]
fn fmt_5_8_the_number_of_a_lost_key_of_a_person_is_not_given_again() {
    // Which stream is written after the loss: only its last batch names the key, or only a conversation does.
    for (id, owner) in [("words", ana_herself()), ("c1", talk())] {
        let scratch = Scratch::new();
        let store = open_on(scratch.path(), SystemDisk);
        written(&store, id, 0, &owner, SAID);
        let place = scratch.path().join("keys/ana/person-1");
        let lost = fs::read(&place).unwrap();
        fs::remove_file(&place).unwrap();
        let (new, after) = if id == "words" { (id, 1) } else { ("other", 0) };
        written(&store, new, after, &ana_herself(), "later");
        written(&store, "c2", 0, &Owner::Person(ana(Some("c2"))), "later");
        assert!(!place.exists());
        assert_eq!(
            line_of(scratch.path(), "ana/c2"),
            format!("keys/ana/person-2 {TODAY}")
        );
        // What the lost one closed is damaged, and the rest is not.
        let first = contents(&store, id).unwrap().remove(0);
        assert!(first == Content::Damaged(path("keys/ana/person-1")));
        assert_eq!(said(&store, "c2").unwrap().len(), 1);
        drop(store);
        fs::write(&place, lost).unwrap();
        let store = open_on(scratch.path(), SystemDisk);
        for id in [id, new, "c2"] {
            assert!(
                said(&store, id).unwrap().iter().all(Option::is_some),
                "{id}"
            );
        }
    }
}

/// If the disk does not say which keys are named, no number is given.
#[test]
fn fmt_5_8_no_number_is_given_while_the_disk_refuses_a_key_of_the_person() {
    let scratch = Scratch::new();
    let store = open_on(scratch.path(), SystemDisk);
    written(&store, "c1", 0, &talk(), SAID);
    drop(store);
    fs::remove_file(scratch.path().join("keys/ana/person-1")).unwrap();
    let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
    let store = open_on(scratch.path(), disk.clone());
    disk.put(Fault::Unreadable("ana/c1"));
    let refused = Err(StoreFailure::Refused(path("keys/ana/c1")));
    assert_eq!(append(&store, "words", 0, &ana_herself(), "b"), refused);
    disk.put(Fault::None);
    written(&store, "words", 0, &ana_herself(), "b");
    assert!(keys(scratch.path()).contains(&"ana/person-2".to_owned()));
}

/// Otherwise its file, put back, would open what the person deleted.
#[test]
fn fmt_5_8_a_lost_key_of_a_person_is_destroyed_with_the_others() {
    for is_named in [true, false] {
        let scratch = Scratch::new();
        let store = open_on(scratch.path(), SystemDisk);
        written(&store, "words", 0, &ana_herself(), SAID);
        if is_named {
            written(&store, "c1", 0, &talk(), SAID);
        }
        fs::remove_file(scratch.path().join("keys/ana/person-1")).unwrap();
        store.destroy(&ana(None)).unwrap();
        assert_eq!(
            line_of(scratch.path(), "ana/person-1"),
            format!("destroyed {TODAY}")
        );
        assert_eq!(said(&store, "words").unwrap(), [None]);
        written(&store, "words", 1, &ana_herself(), "back");
        assert!(keys(scratch.path()).contains(&"ana/person-2".to_owned()));
    }
}

/// No key names it, and a greater one is there.
#[test]
fn fmt_5_8_every_lost_key_of_a_person_is_destroyed_up_to_the_greatest() {
    let scratch = Scratch::new();
    written(
        &open_at(scratch.path(), TODAY),
        "words",
        0,
        &ana_herself(),
        SAID,
    );
    let store = open_at(scratch.path(), NEXT_YEAR);
    written(&store, "words", 1, &ana_herself(), SAID);
    let place = scratch.path().join("keys/ana/person-1");
    fs::remove_file(&place).unwrap();
    store.destroy(&ana(None)).unwrap();
    assert_eq!(
        line_of(scratch.path(), "ana/person-1"),
        format!("destroyed {NEXT_YEAR}")
    );
    assert_eq!(said(&store, "words").unwrap(), [None, None]);
}

#[test]
fn fmt_5_8_the_number_of_a_lost_key_of_the_company_is_not_given_again() {
    let scratch = Scratch::new();
    written(
        &open_at(scratch.path(), TODAY),
        "company",
        0,
        &Owner::Company,
        SAID,
    );
    written(
        &open_at(scratch.path(), NEXT_YEAR),
        "company",
        1,
        &Owner::Company,
        SAID,
    );
    let place = scratch.path().join("keys/_/company-2");
    let lost = fs::read(&place).unwrap();
    fs::remove_file(&place).unwrap();
    let store = open_at(scratch.path(), NEXT_YEAR);
    written(&store, "company", 2, &Owner::Company, SAID);
    drop(store);
    assert_eq!(
        keys(scratch.path()),
        ["_/company-1", "_/company-3", "_/names"]
    );
    fs::write(place, lost).unwrap();
    let store = open_at(scratch.path(), NEXT_YEAR);
    assert_eq!(said(&store, "company").unwrap().iter().flatten().count(), 3);
}

/// Where the lock is not to be trusted. What it closed would never be read.
#[test]
fn sto_1_2_nothing_is_written_with_a_key_whose_name_somebody_took() {
    for name in ["ana/person-1", "ana/c1"] {
        let scratch = Scratch::new();
        let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
        let store = open_on(scratch.path(), disk.clone());
        disk.put(Fault::TakenAtLink(name));
        let refused = StoreFailure::Refused(path(&format!("keys/{name}")));
        assert_eq!(append(&store, "c1", 0, &talk(), SAID), Err(refused));
        disk.put(Fault::None);
        assert_eq!(said(&store, "c1").unwrap(), []);
    }
}

/// Of the conversation, and not those of the company, before it and after it.
#[test]
fn sto_4_13_a_damaged_key_does_not_close_the_other_events_of_its_stream() {
    let scratch = Scratch::new();
    let store = open_on(scratch.path(), SystemDisk);
    written(&store, "c1", 0, &Owner::Company, "a");
    written(&store, "c1", 1, &talk(), "b");
    written(&store, "c1", 2, &Owner::Company, "c");
    fs::write(scratch.path().join("keys/ana/c1"), "half").unwrap();
    let found = contents(&store, "c1").unwrap();
    let expected = [
        Content::Readable("a".to_owned()),
        Content::Damaged(path("keys/ana/c1")),
        Content::Readable("c".to_owned()),
    ];
    assert!(found == expected, "{found:?}");
    written(&store, "c1", 3, &Owner::Company, "d");
    // What the disk refuses may pass, so nothing of it is given.
    drop(store);
    let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
    let store = open_on(scratch.path(), disk.clone());
    disk.put(Fault::Unreadable("ana/c1"));
    let refused = StoreFailure::Refused(path("keys/ana/c1"));
    assert_eq!(contents(&store, "c1").map(drop), Err(refused));
}

#[test]
fn sto_3_2_a_key_that_was_born_years_ahead_is_followed_by_another() {
    let scratch = Scratch::new();
    let owners = [("company", Owner::Company), ("words", ana_herself())];
    for (now, number) in [("9998-01-01T10:00:00.000Z", 0), (TODAY, 1), (TODAY, 2)] {
        let store = open_at(scratch.path(), now);
        for (id, owner) in &owners {
            written(&store, id, number, owner, "a");
            assert!(said(&store, id).unwrap().iter().all(Option::is_some));
        }
    }
    let expected = [
        "_/company-1",
        "_/company-2",
        "_/names",
        "ana/person-1",
        "ana/person-2",
    ];
    assert_eq!(keys(scratch.path()), expected);
}

/// Whoever reads again and decides may not write with it.
#[test]
fn sto_1_2_a_batch_that_ends_elsewhere_makes_no_key() {
    let scratch = Scratch::new();
    let store = open_on(scratch.path(), SystemDisk);
    assert_eq!(
        append(&store, "c1", 5, &talk(), "a"),
        Ok(Appended::EndsElsewhere)
    );
    assert_eq!(keys(scratch.path()), ["_/company-1", "_/names"]);
}

/// Every byte of a key: its sum, who wraps it, when it was born and what is closed.
#[test]
fn fmt_3_9_any_byte_of_a_key_that_changes_is_found_and_closes_only_what_it_encrypts() {
    let scratch = Scratch::new();
    let store = open_on(scratch.path(), SystemDisk);
    written(&store, "c1", 0, &talk(), SAID);
    written(&store, "words", 0, &ana_herself(), SAID);
    drop(store);
    let key = "keys/ana/c1";
    let place = scratch.path().join(key);
    let whole = fs::read(&place).unwrap();
    for at in 0..whole.len() {
        let mut changed = whole.clone();
        changed[at] ^= 1;
        fs::write(&place, changed).unwrap();
        let store = open_on(scratch.path(), SystemDisk);
        assert_eq!(said(&store, "c1"), Err(damaged(key)), "{at}");
        assert_eq!(append(&store, "c1", 1, &talk(), "b"), Err(damaged(key)));
        assert_eq!(said(&store, "words").unwrap().len(), 1);
    }
    // What was read and is wrong is remembered, until it is destroyed.
    let store = open_on(scratch.path(), SystemDisk);
    assert_eq!(said(&store, "c1"), Err(damaged(key)));
    fs::write(&place, whole).unwrap();
    assert_eq!(said(&store, "c1"), Err(damaged(key)));
    store.destroy(&ana(Some("c1"))).unwrap();
    assert_eq!(said(&store, "c1").unwrap(), [None]);
}

/// Its line is right.
#[test]
fn fmt_5_1_a_key_that_does_not_have_its_form_is_damaged() {
    let scratch = Scratch::new();
    let store = open_on(scratch.path(), SystemDisk);
    written(&store, "c1", 0, &talk(), SAID);
    drop(store);
    for wrong in [
        "",
        "storage\n",
        "storage 2026-12-23T10:00:00.000Z",
        "storage 2026-02-30T10:00:00.000Z\n",
        "storage 2026-12-23T10:00:00.000Z\nshort",
        "keys/ana 2026-12-23T10:00:00.000Z\nshort",
        "keys/ana/person-1 2026-12-23T10:00:00.000Z\nshort",
        "destroyed 2026-12-23T10:00:00.000Z\nmore",
        "destroyed\n",
    ] {
        let place = scratch.path().join("keys/ana/c1");
        fs::write(&place, summed(wrong.as_bytes())).unwrap();
        let store = open_on(scratch.path(), SystemDisk);
        assert_eq!(said(&store, "c1"), Err(damaged("keys/ana/c1")), "{wrong:?}");
    }
}

/// While it lasts, only what that key closes is refused.
#[test]
fn sto_4_13_a_key_that_the_disk_refuses_is_not_damage() {
    let scratch = Scratch::new();
    let store = open_on(scratch.path(), SystemDisk);
    written(&store, "c1", 0, &talk(), SAID);
    written(&store, "words", 0, &ana_herself(), SAID);
    drop(store);
    for fault in [Fault::Denied("ana/c1"), Fault::Unreadable("ana/c1")] {
        let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
        let store = open_on(scratch.path(), disk.clone());
        disk.put(fault);
        let refused = StoreFailure::Refused(path("keys/ana/c1"));
        assert_eq!(said(&store, "c1"), Err(refused.clone()));
        assert_eq!(append(&store, "c1", 1, &talk(), "b"), Err(refused));
        assert_eq!(said(&store, "words").unwrap().len(), 1);
        disk.put(Fault::None);
        assert_eq!(said(&store, "c1").unwrap(), [Some(SAID.to_owned())]);
    }
}

fn opens(storage: &Path, byte: u8) -> Result<(), OpenFailure> {
    open_as(storage, SystemDisk, byte, TODAY).map(drop)
}

#[test]
fn fmt_5_4_the_start_refuses_another_installation_key_and_touches_nothing() {
    let scratch = Scratch::new();
    drop(open_on(scratch.path(), SystemDisk));
    fs::write(scratch.path().join(".tmp-1"), "").unwrap();
    let before = paths(scratch.path());
    assert_eq!(opens(scratch.path(), 7), Err(OpenFailure::Key));
    assert_eq!(paths(scratch.path()), before);
    assert_eq!(OpenFailure::Key.code(), Code::StoKey);
}

/// `names`, the one in use of the company and those of the secrets. The others close only what they encrypt.
#[test]
fn fmt_5_4_the_start_looks_at_the_keys_without_which_nothing_works() {
    let scratch = Scratch::new();
    written(
        &open_at(scratch.path(), TODAY),
        "company",
        0,
        &Owner::Company,
        SAID,
    );
    written(
        &open_at(scratch.path(), NEXT_YEAR),
        "company",
        1,
        &Owner::Company,
        SAID,
    );
    let folder = scratch.path().join("keys/_");
    let names = fs::read(folder.join("names")).unwrap();
    for (key, ends) in [
        ("names", true),
        ("company-1", false),
        ("company-2", true),
        ("secrets-1", true),
        ("secrets-2", true),
    ] {
        let place = folder.join(key);
        let whole = fs::read(&place).ok();
        for wrong in [
            &b"half"[..],
            &summed(b"destroyed 2026-12-23T10:00:00.000Z\n"),
        ] {
            fs::write(&place, wrong).unwrap();
            let expected = OpenFailure::Damaged(path(&format!("keys/_/{key}")));
            let expected = if ends { Err(expected) } else { Ok(()) };
            assert_eq!(opens(scratch.path(), KEY), expected, "{key}");
        }
        if ends {
            // The line is right, and it is the key of another place.
            let other = folder.join(if key == "names" { "company-1" } else { "names" });
            fs::copy(other, &place).unwrap();
            assert_eq!(opens(scratch.path(), KEY), Err(OpenFailure::Key), "{key}");
        }
        match whole {
            Some(whole) => fs::write(&place, whole).unwrap(),
            None => fs::remove_file(&place).unwrap(),
        }
    }
    assert_eq!(opens(scratch.path(), KEY), Ok(()));
    fs::remove_file(folder.join("names")).unwrap();
    let missing = OpenFailure::Damaged(path("keys/_/names"));
    assert_eq!(opens(scratch.path(), KEY), Err(missing));
    fs::write(folder.join("names"), names).unwrap();
}

/// What was half done before `format` is deleted, and what is of somebody is not.
#[test]
fn fmt_3_6_a_beginning_with_keys_and_without_format_begins_again() {
    let scratch = Scratch::new();
    drop(open_on(scratch.path(), SystemDisk));
    fs::remove_file(scratch.path().join("format")).unwrap();
    let names = fs::read(scratch.path().join("keys/_/names")).unwrap();
    drop(open_on(scratch.path(), SystemDisk));
    assert_ne!(
        fs::read(scratch.path().join("keys/_/names")).unwrap(),
        names
    );
    fs::remove_file(scratch.path().join("format")).unwrap();
    fs::create_dir(scratch.path().join("keys/ana")).unwrap();
    fs::write(scratch.path().join("keys/ana/person-1"), "of her").unwrap();
    let damaged = OpenFailure::Damaged(path("format"));
    assert_eq!(opens(scratch.path(), KEY), Err(damaged));
    assert!(scratch.path().join("keys/ana/person-1").exists());
}

/// What a killed process left, which may be another name of a key.
#[test]
fn fmt_5_8_no_copy_of_a_destroyed_key_stays() {
    for at_start in [true, false] {
        let scratch = Scratch::new();
        let store = open_on(scratch.path(), SystemDisk);
        written(&store, "c1", 0, &talk(), SAID);
        let copy = scratch.path().join("keys/ana/.tmp-1");
        fs::hard_link(scratch.path().join("keys/ana/c1"), &copy).unwrap();
        if at_start {
            drop(store);
            drop(open_on(scratch.path(), SystemDisk));
        } else {
            store.destroy(&ana(Some("c1"))).unwrap();
        }
        assert!(!copy.exists());
    }
}

/// Whoever destroys all of a person destroys what can be, and tells the rest.
#[test]
fn fmt_5_8_a_key_that_cannot_be_replaced_does_not_save_the_others() {
    let scratch = Scratch::new();
    let store = open_on(scratch.path(), SystemDisk);
    for id in ["c1", "c2", "c3"] {
        written(&store, id, 0, &Owner::Person(ana(Some(id))), SAID);
    }
    let strange = scratch.path().join("keys/ana/c2");
    fs::remove_file(&strange).unwrap();
    fs::create_dir(&strange).unwrap();
    fs::write(strange.join("inside"), "").unwrap();
    drop(store);
    // Some systems say of a folder that it may not be touched, and not that it is one.
    let disk = ForgetfulDisk::over(scratch.path(), Fault::Denied("ana/c2"));
    let store = open_on(scratch.path(), disk);
    assert_eq!(store.destroy(&ana(None)), Err(damaged("keys/ana/c2")));
    for key in ["c1", "c3", "person-1"] {
        let line = line_of(scratch.path(), &format!("ana/{key}"));
        assert!(line.starts_with("destroyed"), "{key}");
    }
}

/// One that is damaged is destroyed too: it may be put back from a backup, and it would open again.
#[test]
fn fmt_5_8_a_damaged_key_is_destroyed() {
    let scratch = Scratch::new();
    let store = open_on(scratch.path(), SystemDisk);
    written(&store, "c1", 0, &talk(), SAID);
    fs::write(scratch.path().join("keys/ana/c1"), "half").unwrap();
    store.destroy(&ana(Some("c1"))).unwrap();
    assert_eq!(
        line_of(scratch.path(), "ana/c1"),
        format!("destroyed {TODAY}")
    );
    assert_eq!(said(&store, "c1").unwrap(), [None]);
}

#[test]
fn sto_1_4_no_key_is_destroyed_nor_made_where_a_link_leads() {
    let elsewhere = Scratch::new();
    let scratch = Scratch::new();
    let store = open_on(scratch.path(), SystemDisk);
    let folder = scratch.path().join("keys");
    fs::rename(&folder, elsewhere.path().join("kept")).unwrap();
    link(elsewhere.path(), &folder);
    let is_damaged = |answer: Result<(), StoreFailure>| {
        assert!(
            matches!(answer, Err(StoreFailure::Damaged(_))),
            "{answer:?}"
        );
    };
    is_damaged(store.destroy(&ana(Some("c1"))));
    is_damaged(store.destroy(&ana(None)));
    is_damaged(append(&store, "c1", 0, &talk(), SAID).map(drop));
    assert_eq!(fs::read_dir(elsewhere.path()).unwrap().count(), 1);
}
