//! What is written and destroyed with keys, cut in any call (ENG-1.15, FMT-5.8): what was confirmed still opens, and what was
//! destroyed never opens again.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use nucifraga_contracts::Hash;
use nucifraga_ports::{Appended, Content, Kept, Known, Owner, Store, StoreFailure};

use super::forgetful::{Fault, ForgetfulDisk, Left};
use super::invented::{Scratch, paths};
use super::owned::{
    BLOB, SAID, TODAY, ana, append, blob, conversation, keep, kept, open_as, open_on, said, talk,
    written,
};
use crate::layout::KeyPath;
use crate::summed::content;
use crate::{Directory, Disk, SystemDisk};

/// What somebody asks for, in this order: things that are born, a key that is destroyed, its stream that is deleted, one who
/// comes late, and a person who goes and comes back.
#[derive(Clone, Copy, Debug)]
enum Act {
    Append(&'static str, Who),
    Keep,
    DestroyTalk,
    DeleteTalk,
    DestroyAna,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Who {
    Company,
    Ana,
    Talk,
    Other,
}

const ACTS: [Act; 13] = [
    Act::Append("company", Who::Company),
    Act::Append("c1", Who::Talk),
    Act::Keep,
    Act::Append("c1", Who::Talk),
    Act::Append("c2", Who::Other),
    Act::Append("words", Who::Ana),
    Act::DestroyTalk,
    Act::Append("c1", Who::Talk),
    Act::DeleteTalk,
    Act::DestroyAna,
    Act::Append("words", Who::Ana),
    Act::Append("c2", Who::Other),
    Act::Append("company", Who::Company),
];

const IDS: [&str; 4] = ["company", "c1", "c2", "words"];

/// What each stream says, by whoever asks.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct Held {
    said: [Vec<Option<String>>; 4],
    is_talk_over: bool,
    is_other_over: bool,
}

fn owner(who: Who) -> Owner {
    match who {
        Who::Company => Owner::Company,
        Who::Ana => Owner::Person(ana(None)),
        Who::Talk => talk(),
        Who::Other => Owner::Person(ana(Some("c2"))),
    }
}

fn place(id: &str) -> usize {
    IDS.iter().position(|one| *one == id).unwrap()
}

impl Held {
    fn look(store: &Directory) -> [Vec<Option<String>>; 4] {
        IDS.map(|id| said(store, id).unwrap())
    }

    fn after(&self, act: Act) -> Self {
        let mut held = self.clone();
        let take = |said: &mut Vec<Option<String>>| said.iter_mut().for_each(|one| *one = None);
        match act {
            Act::Append(id, who) => {
                let is_over = (who == Who::Talk && self.is_talk_over)
                    || (who == Who::Other && self.is_other_over);
                if !is_over {
                    held.said[place(id)].push(Some(SAID.to_owned()));
                }
            }
            Act::Keep => {}
            Act::DestroyTalk => {
                held.is_talk_over = true;
                take(&mut held.said[place("c1")]);
            }
            Act::DeleteTalk => held.said[place("c1")].clear(),
            Act::DestroyAna => {
                held.is_other_over = true;
                for id in ["c1", "c2", "words"] {
                    take(&mut held.said[place(id)]);
                }
            }
        }
        held
    }

    fn ask(&self, store: &Directory, act: Act) -> Result<(), StoreFailure> {
        match act {
            Act::Append(id, who) => {
                let after = i64::try_from(self.said[place(id)].len()).unwrap();
                let answer = append(store, id, after, &owner(who), SAID)?;
                let is_written = matches!(answer, Appended::Written(_));
                let grows = self.after(act).said != self.said;
                assert_eq!(is_written, grows, "{answer:?}");
                assert!(is_written || answer == Appended::KeyDestroyed);
                Ok(())
            }
            Act::Keep => keep(store, "c1", &talk()).map(drop),
            Act::DestroyTalk => store.destroy(&ana(Some("c1"))),
            Act::DeleteTalk => store.delete(&conversation("c1")),
            Act::DestroyAna => store.destroy(&ana(None)),
        }
    }
}

/// Asks for everything until something fails: what was confirmed, and what there would be with the act that failed.
fn write(storage: &Path, disk: &ForgetfulDisk) -> [Held; 2] {
    let mut held = Held::default();
    let Ok(opened) = open_as(storage, disk.clone(), super::invented::KEY, TODAY) else {
        return [held.clone(), held];
    };
    for act in ACTS {
        let next = held.after(act);
        if held.ask(&opened.directory, act).is_err() {
            return [held, next];
        }
        held = next;
    }
    [held.clone(), held]
}

/// Each file of a key is whole or destroyed, and none that was destroyed is there under another name.
fn check_keys(storage: &Path, held: &Held, when: &str) {
    let folder = storage.join("keys/ana");
    if !folder.exists() {
        return;
    }
    let is_destroyed = |name: &str| {
        let object = fs::read(folder.join(name)).unwrap();
        content(&object).is_some_and(|content| content.starts_with(b"destroyed "))
    };
    for name in paths(&folder) {
        let path = KeyPath::as_it_came(format!("keys/ana/{name}"));
        assert!(path.is_ok(), "{when}: {name}");
        let has_to_be = (name == "c1" && held.is_talk_over)
            || (["c2", "person-1798020000"].contains(&name.as_str()) && held.is_other_over);
        assert!(!has_to_be || is_destroyed(&name), "{when}: {name}");
    }
}

fn check(storage: &Path, admitted: &[Held; 2], when: &str) {
    let store = open_on(storage, ForgetfulDisk::over(storage, Fault::None));
    let found = Held::look(&store);
    let is_admitted = admitted.iter().any(|held| held.said == found);
    assert!(is_admitted, "{when}: {found:?}, and not {admitted:?}");
    check_keys(storage, &admitted[0], when);
}

#[test]
fn eng_1_15_what_was_confirmed_opens_and_what_was_destroyed_does_not_after_a_cut_in_any_call() {
    for calls in 0.. {
        let scratch = Scratch::new();
        let disk = ForgetfulDisk::over(scratch.path(), Fault::Cut(calls));
        let admitted = write(scratch.path(), &disk);
        for left in Left::ALL {
            let found = disk.after_a_cut(scratch.path(), left);
            let when = format!("{calls} calls, {left:?}");
            check(found.path(), &admitted, &when);
        }
        if !disk.failed() {
            return;
        }
    }
}

/// The next process begins over what the killed one left without flushing, and then the power is cut. The beginning of a
/// storage is cut in `cuts`.
#[test]
fn eng_1_15_the_same_after_a_killed_process_and_a_cut_while_the_next_one_starts() {
    for calls in 0.. {
        let mut is_open = false;
        for again in 0.. {
            let scratch = Scratch::new();
            let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
            drop(open_on(scratch.path(), disk.clone()));
            disk.put(Fault::Cut(calls));
            let admitted = write(scratch.path(), &disk);
            if !disk.failed() {
                return;
            }
            // Each sixth call: the starts are long, and each cut of the first one meets all of them in turn.
            disk.put(Fault::Cut(again * 6 + calls % 6));
            is_open |= open_as(scratch.path(), disk.clone(), super::invented::KEY, TODAY).is_ok();
            let found = disk.after_a_cut(scratch.path(), Left::Some(1));
            check(
                found.path(),
                &admitted,
                &format!("{calls} calls and {again}"),
            );
            if is_open {
                break;
            }
        }
    }
}

/// What is asked for after a failure, alone.
#[derive(Clone, Copy, Debug)]
enum Asked {
    Read,
    Blob,
    Append,
    Keep,
    DestroyTalk,
    DestroyAna,
}

const ASKED: [Asked; 6] = [
    Asked::Read,
    Asked::Blob,
    Asked::Append,
    Asked::Keep,
    Asked::DestroyTalk,
    Asked::DestroyAna,
];

/// What it told.
#[derive(Debug, PartialEq)]
enum Told {
    Says(Vec<Option<String>>),
    Blob(Option<Content<Vec<u8>>>),
    Written,
    Kept(Hash),
    /// The key of the conversation was destroyed: nobody reads again what it closed, and it is never made again.
    Over,
    /// Those that the person had were destroyed.
    Gone,
    Nothing,
}

fn ask(store: &Directory, asked: Asked, name: &Hash) -> Told {
    let told = match asked {
        Asked::Read => said(store, "c1").map(Told::Says),
        Asked::Blob => blob(store, "c1", name).map(Told::Blob),
        Asked::Append => return write_at_the_end(store),
        Asked::Keep => keep(store, "c1", &talk()).map(|kept| match kept {
            Kept::As(name) => Told::Kept(name),
            Kept::KeyDestroyed => Told::Over,
        }),
        Asked::DestroyTalk => store.destroy(&ana(Some("c1"))).map(|()| Told::Over),
        Asked::DestroyAna => store.destroy(&ana(None)).map(|()| Told::Gone),
    };
    told.unwrap_or(Told::Nothing)
}

fn write_at_the_end(store: &Directory) -> Told {
    for after in 0..4 {
        match append(store, "c1", after, &talk(), "new") {
            Ok(Appended::EndsElsewhere) => {}
            Ok(Appended::Written(_)) => return Told::Written,
            Ok(Appended::KeyDestroyed) => return Told::Over,
            Err(_) => return Told::Nothing,
        }
    }
    panic!("the stream ends nowhere")
}

/// A key that is born twice, of the person and of the thing, and then destroyed.
fn live(store: &Directory) -> Result<(), StoreFailure> {
    keep(store, "c1", &talk())?;
    append(store, "c1", 1, &talk(), "b")?;
    store.destroy(&ana(Some("c1")))
}

fn look(storage: &Path, (told, name): (&Told, &Hash), when: &str) {
    let store = open_on(storage, ForgetfulDisk::over(storage, Fault::None));
    let found = said(&store, "c1").unwrap();
    let read = |name| blob(&store, "c1", name).unwrap();
    let is_true = match told {
        Told::Says(texts) => found == *texts,
        Told::Blob(told) => read(name) == *told,
        Told::Written => found.last() == Some(&Some("new".to_owned())),
        Told::Kept(name) => read(name) == Some(Content::Readable(BLOB.to_vec())),
        Told::Over => {
            let is_over = append(&store, "c9", 0, &talk(), "late");
            found.iter().all(Option::is_none) && is_over == Ok(Appended::KeyDestroyed)
        }
        Told::Gone => found.iter().all(Option::is_none),
        Told::Nothing => true,
    };
    assert!(is_true, "{when}: {told:?}, and there is {found:?}");
}

/// Where the person has no key yet, or already has a conversation with a blob.
#[derive(Clone, Copy, Debug)]
enum Before {
    Nothing,
    Conversation,
}

/// What happens after so many calls.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Failure {
    /// One of them fails.
    Once,
    /// The disk answers nothing for a while, to the same process.
    AWhile,
    /// The process is killed, and another one begins.
    Killed,
}

/// Fails after so many calls, asks for one thing and cuts the power. It gives whether there were so many.
fn try_one(calls: usize, asked: Asked, before: Before, failure: Failure) -> bool {
    let scratch = Scratch::new();
    let storage = scratch.path();
    let name = {
        let store = open_on(storage, ForgetfulDisk::over(storage, Fault::None));
        if let Before::Conversation = before {
            written(&store, "c1", 0, &talk(), "a");
            kept(&store, "c1", &talk())
        } else {
            Hash::of_bytes(b"none")
        }
    };
    let disk = ForgetfulDisk::over(storage, Fault::None);
    let mut store = open_on(storage, disk.clone());
    disk.put(match failure {
        Failure::Once => Fault::Once(calls, ErrorKind::Other),
        Failure::AWhile | Failure::Killed => Fault::Cut(calls),
    });
    if live(&store).is_ok() && !disk.failed() {
        return false;
    }
    disk.put(Fault::None);
    if failure == Failure::Killed {
        drop(store);
        store = open_on(storage, disk.clone());
    }
    let told = ask(&store, asked, &name);
    for left in [Left::Nothing, Left::Some(1)] {
        let found = disk.after_a_cut(storage, left);
        let when = format!("{calls} calls, {asked:?}, {before:?}, {failure:?}, {left:?}");
        look(found.path(), (&told, &name), &when);
    }
    true
}

#[test]
fn fmt_5_8_what_is_told_of_a_key_after_a_call_that_failed_is_on_disk() {
    for asked in ASKED {
        for before in [Before::Nothing, Before::Conversation] {
            for failure in [Failure::Once, Failure::AWhile] {
                assert!((0..).any(|calls| !try_one(calls, asked, before, failure)));
            }
        }
    }
}

#[test]
fn fmt_5_8_what_is_told_of_a_key_after_a_process_was_killed_is_on_disk() {
    for asked in ASKED {
        for before in [Before::Nothing, Before::Conversation] {
            assert!((0..).any(|calls| !try_one(calls, asked, before, Failure::Killed)));
        }
    }
}

/// In any call, also those that only read: nothing is told as damage, and the next operation works.
#[test]
fn sto_4_13_after_one_failure_in_any_call_with_keys_the_next_operation_works() {
    for asked in ASKED {
        for calls in 0.. {
            let scratch = Scratch::new();
            let store = open_on(
                scratch.path(),
                ForgetfulDisk::over(scratch.path(), Fault::None),
            );
            written(&store, "c1", 0, &talk(), "a");
            let name = kept(&store, "c1", &talk());
            drop(store);
            let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
            let store = open_on(scratch.path(), disk.clone());
            disk.put(Fault::AnyOnce(calls));
            ask(&store, asked, &name);
            let has_failed = disk.failed();
            disk.put(Fault::None);
            let when = format!("{asked:?}, {calls} calls");
            assert_ne!(ask(&store, asked, &name), Told::Nothing, "{when}");
            assert!(said(&store, "c1").is_ok(), "{when}");
            if !has_failed {
                break;
            }
        }
    }
}

/// A key is destroyed also in a full disk, whichever call finds it full.
#[test]
fn sto_1_10_destroying_a_key_has_the_room_of_the_reserve_in_every_call() {
    for thing in [Some("c1"), None] {
        for calls in 0.. {
            let scratch = Scratch::new();
            let store = open_on(scratch.path(), SystemDisk);
            written(&store, "c1", 0, &talk(), "a");
            drop(store);
            let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
            let store = open_on(scratch.path(), disk.clone());
            disk.put(Fault::Once(calls, ErrorKind::StorageFull));
            assert_eq!(store.destroy(&ana(thing)), Ok(()), "{calls} calls");
            let has_failed = disk.failed();
            disk.put(Fault::None);
            assert_eq!(said(&store, "c1").unwrap(), [None]);
            if !has_failed {
                break;
            }
        }
    }
}

/// Without random bytes nothing is written, and least of all with a key of zeros.
#[test]
fn eng_1_4_without_random_bytes_nothing_is_written_with_a_key() {
    use super::invented::{ChanceFor, open_with};
    use std::sync::atomic::AtomicU64;
    type Operation = fn(&Directory) -> Result<bool, StoreFailure>;
    let operations: [Operation; 2] = [
        |store| append(store, "c1", 0, &talk(), "a").map(|answer| answer != Appended::KeyDestroyed),
        |store| keep(store, "c1", &talk()).map(|answer| answer != Kept::KeyDestroyed),
    ];
    for operation in operations {
        let scratch = Scratch::new();
        let is_written = |times| {
            let randomness = ChanceFor(AtomicU64::new(times));
            let Ok(store) = open_with(scratch.path(), SystemDisk, randomness) else {
                return false;
            };
            let answer = operation(&store);
            assert!(!matches!(answer, Err(StoreFailure::Damaged(_))));
            let files = paths(scratch.path());
            let is_there = files.iter().any(|path| path.contains("/c1/"));
            assert_eq!(is_there, answer.is_ok(), "{times} times");
            answer.is_ok()
        };
        assert!((0..).any(is_written));
        assert!(
            open_on(scratch.path(), SystemDisk)
                .read(&conversation("c1"), Known::Nothing)
                .is_ok()
        );
    }
}

/// Looking at the key, closing and writing are one act: once it is destroyed, no event more is written, not even by whoever
/// had looked at the key before.
#[test]
fn fmt_5_8_a_key_is_not_destroyed_while_somebody_writes_with_it() {
    for _ in 0..50 {
        let scratch = Scratch::new();
        let store = open_on(
            scratch.path(),
            ForgetfulDisk::over(scratch.path(), Fault::None),
        );
        let has_begun = std::sync::Barrier::new(2);
        let count = || said(&store, "c1").unwrap().len();
        let when_destroyed = std::thread::scope(|threads| {
            threads.spawn(|| {
                for after in 0.. {
                    match append(&store, "c1", after, &talk(), "a").unwrap() {
                        Appended::Written(_) if after == 0 => drop(has_begun.wait()),
                        Appended::Written(_) => {}
                        answer => return assert_eq!(answer, Appended::KeyDestroyed),
                    }
                }
            });
            has_begun.wait();
            store.destroy(&ana(Some("c1"))).unwrap();
            count()
        });
        assert_eq!(count(), when_destroyed);
    }
}

/// It is looked at before the start, which would take it away.
#[test]
fn fmt_5_8_another_name_of_a_destroyed_key_is_no_longer_on_disk_or_it_is_told() {
    let scratch = Scratch::new();
    let store = open_on(scratch.path(), SystemDisk);
    written(&store, "c1", 0, &talk(), "a");
    let copy = scratch.path().join("keys/ana/.tmp-1");
    fs::copy(scratch.path().join("keys/ana/c1"), &copy).unwrap();
    drop(store);
    for thing in [Some("c1"), None] {
        // It appears once the storage is open.
        let kept = fs::read(&copy).unwrap();
        fs::remove_file(&copy).unwrap();
        let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
        let store = open_on(scratch.path(), disk.clone());
        disk.flush(disk.create(&copy, &kept).unwrap()).unwrap();
        disk.flush_folder(copy.parent().unwrap()).unwrap();
        disk.put(Fault::Denied(".tmp-1"));
        let refused = StoreFailure::Refused(crate::layout::path("keys/ana/.tmp-1"));
        assert_eq!(store.destroy(&ana(thing)), Err(refused));
        disk.put(Fault::None);
        store.destroy(&ana(thing)).unwrap();
        let found = disk.after_a_cut(scratch.path(), Left::Nothing);
        assert!(!found.path().join("keys/ana/.tmp-1").exists());
        fs::write(&copy, kept).unwrap();
    }
}
