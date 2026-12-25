//! The disk of the tests answers as the true one (TST-1.1): the same calls, made at random, over both. And a cut takes from
//! it what the system did not promise (STO-1.4), which is not compared.

use std::collections::BTreeSet;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use super::{Fault, ForgetfulDisk, Left, chance};
use crate::tests::invented::Scratch;
use crate::{Disk, SystemDisk, Thing};

/// Where things are made, one inside another. The first one is always there.
const PLACES: [&str; 12] = [
    "", "a", "b", "c", "d", "e", "f", "a/a", "a/b", "b/a", "b/b", "a/a/a",
];
const RUNS: u64 = 80;
const CALLS: u64 = 100;

/// What a call answers. Each system says in its own way why it refuses, but for what the storage asks: that nothing has this
/// name, or that something has it.
type Answer = Result<String, Option<ErrorKind>>;

fn told<T: std::fmt::Debug>(answer: io::Result<T>) -> Answer {
    let kind = |refused: io::Error| {
        let is_asked = [ErrorKind::NotFound, ErrorKind::AlreadyExists].contains(&refused.kind());
        is_asked.then_some(refused.kind())
    };
    answer.map(|it| format!("{it:?}")).map_err(kind)
}

fn length(disk: &dyn Disk, path: &Path) -> io::Result<Option<u64>> {
    disk.look(path).map(|thing| match thing {
        Thing::File { length, .. } => Some(length),
        Thing::Folder | Thing::Strange => None,
    })
}

/// Without the `/` that joining nothing leaves at the end.
fn at(scratch: &Scratch, place: &str) -> PathBuf {
    scratch.path().join(place).components().collect()
}

const KINDS: usize = 15;
const LAST_CREATE: usize = 2;
const LINK: usize = 4;
const REPLACE: usize = 5;
const REMOVE_FOLDER: usize = 9;
const MOVE: usize = 13;

/// Makes a call of one kind over what is in `from` and in `to`. What it writes, nobody else does.
fn call(disk: &dyn Disk, (kind, number): (usize, u64), [from, to]: [&Path; 2]) -> Answer {
    let content = number.to_string();
    let create = || disk.create(to, content.as_bytes());
    match kind {
        0 | 1 => told(create().and_then(|file| disk.flush(file))),
        2 => told(create().map(drop)),
        3 => told(disk.flush_file(to)),
        LINK => told(disk.link(from, to)),
        REPLACE => told(disk.replace(from, to)),
        6 => told(disk.remove(to)),
        7 | 8 => told(disk.make_folder(to)),
        REMOVE_FOLDER => told(disk.remove_folder(to)),
        10 => told(disk.flush_folder(to)),
        11 => told(disk.names(to)),
        12 => told(disk.read(to)),
        MOVE => told(disk.move_to(from, to)),
        _ => told(disk.target(to)).and_then(|_| told(length(disk, to))),
    }
}

/// Whether the storage never asks it, and each system does it in its own way: to go through a file as if it were a folder,
/// to make a file where there is a folder, to link or replace a folder, to give a file the name that it already has, or to
/// take something inside itself or where there is something.
fn is_never_asked(disk: &dyn Disk, kind: usize, [from, to]: [&Path; 2]) -> bool {
    let is_file = |path: &Path| matches!(disk.look(path), Ok(Thing::File { .. }));
    let is_through_a_file = |path: &Path| path.ancestors().skip(1).any(is_file);
    // Each file has its own content.
    let is_the_same = || {
        let one = disk.read(from);
        one.is_ok_and(|one| Some(one) == disk.read(to).ok())
    };
    let gives_a_name = [LINK, REPLACE].contains(&kind);
    let is_strange =
        || is_through_a_file(from) || matches!(disk.look(from), Ok(Thing::Folder)) || is_the_same();
    let is_over_a_folder = kind <= LAST_CREATE && matches!(disk.look(to), Ok(Thing::Folder));
    let is_a_wrong_move =
        || is_through_a_file(from) || to.starts_with(from) || disk.look(to).is_ok();
    is_through_a_file(to)
        || is_over_a_folder
        || (gives_a_name && is_strange())
        || (kind == MOVE && is_a_wrong_move())
}

/// Nothing, a folder, or a file with its length and what it holds.
type Holds = Option<(Option<u64>, Option<Vec<u8>>)>;

/// What there is in each place.
fn whole(disk: &dyn Disk, scratch: &Scratch) -> Vec<Holds> {
    let paths = PLACES.map(|place| at(scratch, place));
    let look = |path: &PathBuf| Some((length(disk, path).ok()?, disk.read(path).ok()));
    paths.iter().map(look).collect()
}

#[test]
fn tst_1_1_the_disk_of_the_tests_answers_and_leaves_what_the_true_one_does() {
    let mut done = [0; KINDS];
    // All of them, because each system may have several.
    let mut different = Vec::new();
    let mut replaced = 0;
    for run in 0..RUNS {
        let [true_one, other] = [Scratch::new(), Scratch::new()];
        let disk = ForgetfulDisk::over(other.path(), Fault::None);
        for number in run * CALLS..(run + 1) * CALLS {
            let any = |choice: u64, of: usize| {
                let chance = chance(number * 5 + choice, Path::new(""));
                usize::try_from(chance % of as u64).unwrap()
            };
            let kind = any(0, KINDS);
            // Half of the times, one where there is something: a file, if it gets another name.
            let there = |is_one: fn(&Thing) -> bool| {
                let is_there = |place: &&str| {
                    let found = SystemDisk.look(&at(&true_one, place));
                    found.is_ok_and(|thing| is_one(&thing))
                };
                PLACES.into_iter().filter(is_there).collect()
            };
            let choose = |choice: u64, there: Vec<&'static str>| match any(choice, 2) {
                1 if !there.is_empty() => there[any(choice + 1, there.len())],
                _ => PLACES[any(choice + 1, PLACES.len())],
            };
            let places = [
                match kind {
                    MOVE => choose(1, there(|_| true)),
                    _ => choose(1, there(|thing| *thing != Thing::Folder)),
                },
                choose(3, there(|_| true)),
            ];
            let [from, to] = places.map(|place| at(&true_one, place));
            // Nobody takes away the folder where everything is.
            let is_whole = kind == REMOVE_FOLDER && places[1].is_empty();
            if is_whole || is_never_asked(&SystemDisk, kind, [&from, &to]) {
                continue;
            }
            let was_there = SystemDisk.look(&to).is_ok();
            let expected = call(&SystemDisk, (kind, number), [&from, &to]);
            let [from, to] = places.map(|place| at(&other, place));
            let answer = call(&disk, (kind, number), [&from, &to]);
            if answer != expected {
                different.push((kind, places, answer, expected.clone()));
            }
            done[kind] += usize::from(expected.is_ok());
            replaced += usize::from(expected.is_ok() && kind == REPLACE && was_there);
        }
        assert_eq!(
            whole(&disk, &other),
            whole(&SystemDisk, &true_one),
            "{run}: {different:?}"
        );
        // What is taken from memory to the true disk is the same too.
        assert_eq!(
            whole(&SystemDisk, &disk.copied()),
            whole(&SystemDisk, &true_one)
        );
    }
    assert_eq!(different, []);
    assert!(done.iter().all(|times| *times >= 20), "{done:?}");
    assert!(replaced >= 20, "{replaced}");
}

/// A call that changes the names of the folder `a`.
type Change = fn(&ForgetfulDisk, &Path) -> io::Result<()>;

const CHANGES: [(&str, Change); 9] = [
    ("a new file", |disk, a| {
        disk.flush(disk.create(&a.join("new"), b"1234")?)
    }),
    ("a link", |disk, a| {
        disk.link(&a.join("old"), &a.join("new"))
    }),
    ("a rename", |disk, a| {
        disk.replace(&a.join("old"), &a.join("new"))
    }),
    ("a move", |disk, a| {
        disk.move_to(&a.join("old"), &a.join("new"))
    }),
    ("a rename over another", |disk, a| {
        disk.flush(disk.create(&a.join("new"), b"1234")?)?;
        disk.replace(&a.join("new"), &a.join("old"))
    }),
    ("a new file that somebody else flushes", |disk, a| {
        drop(disk.create(&a.join("new"), b"1234")?);
        disk.flush_file(&a.join("new"))
    }),
    ("a removal", |disk, a| disk.remove(&a.join("old"))),
    ("a new folder", |disk, a| disk.make_folder(&a.join("new"))),
    ("a folder that goes", |disk, a| {
        disk.remove_folder(&a.join("empty"))
    }),
];

/// The folders `a`, with a file and a folder, and `b`, all of it on disk.
fn two_folders(scratch: &Scratch) -> (ForgetfulDisk, [PathBuf; 2]) {
    let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
    let [a, b] = ["a", "b"].map(|name| at(scratch, name));
    for folder in [&a, &b, &a.join("empty")] {
        disk.make_folder(folder).unwrap();
    }
    disk.write(&a.join("old"), "old");
    for folder in [scratch.path(), &a, &b] {
        disk.flush_folder(folder).unwrap();
    }
    (disk, [a, b])
}

fn holds(disk: &ForgetfulDisk, a: &Path) -> [Holds; 3] {
    ["old", "new", "empty"].map(|name| {
        let path = a.join(name);
        Some((length(disk, &path).ok()?, disk.read(&path).ok()))
    })
}

/// On this and on the next one rests every test of cuts.
#[test]
fn sto_1_4_in_the_disk_of_the_tests_a_name_changes_only_when_its_folder_is_flushed() {
    for (what, change) in CHANGES {
        let scratch = Scratch::new();
        let (disk, [a, b]) = two_folders(&scratch);
        let before = holds(&disk, &a);
        change(&disk, &a).unwrap();
        let after = holds(&disk, &a);
        assert_ne!(before, after, "{what}");
        let left = |left| holds(&disk.after_a_cut(left), &a);
        assert_eq!(left(Left::Nothing), before, "{what}");
        assert_eq!(left(Left::Names), after, "{what}");
        disk.flush_folder(&b).unwrap();
        disk.flush_folder(scratch.path()).unwrap();
        assert_eq!(left(Left::Nothing), before, "{what}, and other folders");
        disk.flush_folder(&a).unwrap();
        assert_eq!(left(Left::Nothing), after, "{what}, flushed");
    }
}

#[test]
fn sto_1_4_in_the_disk_of_the_tests_a_content_is_whole_only_when_it_is_flushed() {
    let scratch = Scratch::new();
    let (disk, [a, _]) = two_folders(&scratch);
    let [new, other] = ["new", "other"].map(|name| a.join(name));
    let file = disk.create(&new, b"1234").unwrap();
    // Another name of the same file.
    disk.link(&new, &other).unwrap();
    disk.flush_folder(&a).unwrap();
    let read = |left| {
        let found = disk.after_a_cut(left);
        [&new, &other].map(|name| found.read(name).unwrap())
    };
    assert_eq!(read(Left::Nothing), [b"12", b"12"]);
    assert_eq!(read(Left::Names), [b"12", b"12"]);
    assert_eq!(read(Left::Everything), [b"1234", b"1234"]);
    let some = (0..20).map(|choice| read(Left::Some(choice))[0].len());
    assert_eq!(BTreeSet::from_iter(some), BTreeSet::from([2, 4]));
    disk.flush(file).unwrap();
    assert_eq!(read(Left::Nothing), [b"1234", b"1234"]);
}

/// What is taken from a folder to another one is whole in one of the two, whatever was flushed.
#[test]
fn sto_4_10_in_the_disk_of_the_tests_what_is_moved_is_in_one_of_both_places() {
    let flushes: [(&[usize], bool); 4] =
        [(&[], false), (&[0], false), (&[1], false), (&[0, 1], true)];
    for (flushed, is_on_disk) in flushes {
        let scratch = Scratch::new();
        let (disk, folders) = two_folders(&scratch);
        let [a, b] = &folders;
        let [from, to] = [a.join("empty"), b.join("other")];
        disk.write(&from.join("inside"), "whole");
        disk.move_to(&from, &to).unwrap();
        for folder in flushed {
            disk.flush_folder(&folders[*folder]).unwrap();
        }
        let is_moved = |left| {
            let found = disk.after_a_cut(left);
            let inside = [&from, &to].map(|place| found.read(&place.join("inside")).ok());
            assert!(inside.contains(&None) && inside.contains(&Some(b"whole".to_vec())));
            inside[0].is_none()
        };
        assert_eq!(is_moved(Left::Nothing), is_on_disk, "{flushed:?}");
        assert!(is_moved(Left::Everything));
        let some: BTreeSet<bool> = (0..20).map(|choice| is_moved(Left::Some(choice))).collect();
        assert_eq!(some.len(), if is_on_disk { 1 } else { 2 });
    }
}
