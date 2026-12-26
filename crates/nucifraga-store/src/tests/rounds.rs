//! Files and folders that are flushed several at once, and end in any order (STO-4.1, STO-4.10): nothing that says that a copy is
//! whole has its name before all of them, and nothing is deleted while one is in course.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, sleep};
use std::time::Duration;

use nucifraga_ports::Owner;

use super::forgetful::{Fault, ForgetfulDisk, Left};
use super::invented::{Chance, KEY, key, paths_on};
use super::owned::{SAID, TODAY, open_as, written};
use super::state::{NEXT_YEAR, Place, outside, state_on};
use crate::at_once::{at_once, flushes_at_once};
use crate::copy::{Copy, IN_A_ROUND};
use crate::files::Files;
use crate::refusal::{Refused, at};
use crate::{
    Created, Damage, Disk, Kept, Place as Into, RestoreFailure, RestoreOrder, Thing, restore,
};

/// For what is tried apart from a copy, on every system.
const AT_ONCE: usize = 8;

/// With them a copy is good.
const LAST: [&str; 3] = ["backup.sha256", "backup.json", "complete"];

#[derive(Default)]
struct Seen {
    in_course: usize,
    /// The most that there were at once.
    most: usize,
    /// What was made, or has a new name inside, and nobody has flushed since.
    files: BTreeSet<PathBuf>,
    folders: BTreeSet<PathBuf>,
    /// Of which path is each one that waits to be flushed. The disk in memory has other names for them.
    created: BTreeMap<PathBuf, PathBuf>,
    /// What was deleted before it was flushed, as only a copy that fails does.
    unflushed: Vec<String>,
    wrong: Vec<String>,
}

/// A disk where each flush takes another time, which another `order` changes.
#[derive(Clone)]
struct Watched {
    disk: ForgetfulDisk,
    order: u64,
    seen: Arc<Mutex<Seen>>,
}

impl Watched {
    fn new(disk: &ForgetfulDisk, order: u64) -> Self {
        let (disk, seen) = (disk.clone(), Arc::default());
        Self { disk, order, seen }
    }

    fn flushed(&self, path: &Path, flush: impl FnOnce() -> io::Result<()>) -> io::Result<()> {
        {
            let mut seen = self.seen.lock().unwrap();
            seen.in_course = seen.in_course.saturating_add(1);
            seen.most = seen.most.max(seen.in_course);
        }
        let mut hasher = DefaultHasher::new();
        (self.order, path.file_name()).hash(&mut hasher);
        sleep(Duration::from_micros(hasher.finish() % 200));
        let flushed = flush();
        let mut seen = self.seen.lock().unwrap();
        seen.in_course = seen.in_course.saturating_sub(1);
        if flushed.is_ok() {
            seen.files.remove(path);
            seen.folders.remove(path);
        }
        flushed
    }

    /// Something that may not be done while a flush is in course.
    fn alone(&self, what: &str, path: &Path) {
        let mut seen = self.seen.lock().unwrap();
        if seen.in_course > 0 {
            seen.wrong.push(format!("{what} {}", path.display()));
        }
    }

    fn made(&self, path: &Path) {
        let above = path.parent().unwrap().to_owned();
        self.seen.lock().unwrap().folders.insert(above);
    }

    /// Nothing was wrong. It gives how many flushes there were at once.
    fn most(&self) -> usize {
        let seen = self.seen.lock().unwrap();
        assert_eq!(seen.wrong, [""; 0]);
        assert_eq!(seen.in_course, 0);
        seen.most
    }
}

impl Disk for Watched {
    fn create(&self, path: &Path, content: &[u8]) -> io::Result<Created> {
        self.made(path);
        self.seen.lock().unwrap().files.insert(path.to_owned());
        let created = self.disk.create(path, content)?;
        let this = created.path().to_owned();
        let mut seen = self.seen.lock().unwrap();
        seen.created.insert(this, path.to_owned());
        drop(seen);
        Ok(created)
    }

    fn flush(&self, file: Created) -> io::Result<()> {
        let path = self.seen.lock().unwrap().created[file.path()].clone();
        self.flushed(&path, || self.disk.flush(file))
    }

    fn flush_file(&self, path: &Path) -> io::Result<()> {
        self.disk.flush_file(path)
    }

    fn link(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.disk.link(from, to)
    }

    fn replace(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.alone("a name for", to);
        if LAST.iter().any(|name| to.ends_with(name)) {
            let mut seen = self.seen.lock().unwrap();
            // Its own folder is flushed after it.
            let folders = seen.folders.iter().filter(|one| to.parent() != Some(one));
            let left = seen.files.iter().chain(folders).next();
            if let Some(left) = left {
                let wrong = format!("{} before {}", to.display(), left.display());
                seen.wrong.push(wrong);
            }
        }
        self.disk.replace(from, to)
    }

    fn move_to(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.alone("a move of", from);
        self.disk.move_to(from, to)
    }

    fn remove(&self, path: &Path) -> io::Result<()> {
        self.alone("a deletion of", path);
        let mut seen = self.seen.lock().unwrap();
        if seen.files.remove(path) {
            seen.unflushed.push(path.display().to_string());
        }
        drop(seen);
        self.disk.remove(path)
    }

    fn make_folder(&self, path: &Path) -> io::Result<()> {
        self.made(path);
        self.disk.make_folder(path)
    }

    fn remove_folder(&self, path: &Path) -> io::Result<()> {
        self.alone("a deletion of", path);
        self.seen.lock().unwrap().folders.remove(path);
        self.disk.remove_folder(path)
    }

    fn flush_folder(&self, path: &Path) -> io::Result<()> {
        self.flushed(path, || self.disk.flush_folder(path))
    }

    fn names(&self, path: &Path) -> io::Result<Vec<OsString>> {
        self.disk.names(path)
    }

    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        self.disk.read(path)
    }

    fn target(&self, path: &Path) -> io::Result<Option<PathBuf>> {
        self.disk.target(path)
    }

    fn look(&self, path: &Path) -> io::Result<Thing> {
        self.disk.look(path)
    }
}

/// With more files than one round has.
fn many() -> Place {
    let place = Place::empty();
    let store = place.open_at(TODAY);
    for id in 0..=IN_A_ROUND {
        written(&store, &format!("c{id}"), 0, &Owner::Nobody, SAID);
    }
    drop(store);
    place
}

fn restore_on(place: &Place, disk: impl Disk + 'static) -> Result<(), RestoreFailure> {
    let order = RestoreOrder {
        source: place.at("backup"),
        key: &key(KEY),
        place: Into::Storage {
            path: place.at("storage"),
            kept: Kept::Prevents,
        },
    };
    let restored = restore(&order, outside(disk));
    restored.map(drop).map_err(|it| it.reason)
}

#[test]
fn sto_4_1_each_thing_is_done_once_and_no_more_at_once_than_the_threads() {
    for count in [0, 1, AT_ONCE - 1, AT_ONCE, 200] {
        let [now, most] = [(); 2].map(|()| AtomicUsize::new(0));
        let done = Mutex::new(Vec::new());
        let act = |thing: usize| {
            most.fetch_max(now.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
            sleep(Duration::from_micros(200));
            done.lock().unwrap().push(thing);
            now.fetch_sub(1, Ordering::SeqCst);
            Ok(())
        };
        at_once(AT_ONCE, (0..count).collect(), act).unwrap();
        let mut done = done.into_inner().unwrap();
        done.sort_unstable();
        assert_eq!(done, (0..count).collect::<Vec<_>>());
        assert!(most.into_inner() <= AT_ONCE);
    }
}

/// Of any path.
fn refused(reason: ErrorKind) -> Refused {
    at("a")(reason.into())
}

/// Two that wait for each other end only if they are done at once.
#[test]
fn sto_4_1_several_are_done_at_once() {
    let arrived = AtomicUsize::new(0);
    let act = |_: usize| {
        arrived.fetch_add(1, Ordering::SeqCst);
        for _ in 0..20_000 {
            if arrived.load(Ordering::SeqCst) == 2 {
                return Ok(());
            }
            sleep(Duration::from_millis(1));
        }
        Err(refused(ErrorKind::TimedOut))
    };
    assert!(at_once(AT_ONCE, vec![0, 1], act).is_ok());
}

#[test]
fn sto_4_1_one_that_fails_is_told_once_the_others_have_ended() {
    for failing in [0, 5, 39] {
        let in_course = AtomicUsize::new(0);
        let act = |thing: usize| {
            in_course.fetch_add(1, Ordering::SeqCst);
            if thing != failing {
                sleep(Duration::from_millis(1));
            }
            in_course.fetch_sub(1, Ordering::SeqCst);
            if thing == failing {
                return Err(refused(ErrorKind::StorageFull));
            }
            Ok(())
        };
        let failed = at_once(AT_ONCE, (0..40).collect(), act).unwrap_err();
        assert!(failed.is_full());
        assert_eq!(in_course.into_inner(), 0);
    }
}

/// The others only end what they had begun.
#[test]
fn sto_4_1_after_one_that_fails_no_other_begins() {
    let begun = AtomicUsize::new(0);
    let act = |thing: usize| {
        begun.fetch_add(1, Ordering::SeqCst);
        if thing == 0 {
            return Err(refused(ErrorKind::Other));
        }
        sleep(Duration::from_millis(5));
        Ok(())
    };
    assert!(at_once(AT_ONCE, (0..1_000).collect(), act).is_err());
    assert!(begun.into_inner() < 500);
}

/// Some systems do not delete what somebody has open.
#[test]
fn sto_4_1_what_waits_to_be_flushed_is_never_deleted() {
    let place = Place::empty();
    let disk = Watched::new(&place.disk, 0);
    let mut copy = Copy::new(Files {
        storage: place.at("apart"),
        sign: "",
        disk: Arc::new(disk.clone()),
        randomness: Arc::new(Chance),
    });
    for name in ["a/1", "a/2", "b/1"] {
        copy.put(name.to_owned(), b"").unwrap();
    }
    copy.take_out("a").unwrap();
    assert_eq!(disk.seen.lock().unwrap().unflushed, [""; 0]);
    copy.flush().unwrap();
    assert_eq!(paths_on(&place.disk, &place.at("apart")), ["b/1"]);
}

/// `join` says it, and nobody takes the round for good.
#[test]
fn eng_1_4_a_mistake_in_one_of_them_does_not_pass_for_a_flush() {
    let caller = thread::current().id();
    let act = |_: usize| {
        if thread::current().id() == caller {
            // The others have time to arrive.
            sleep(Duration::from_millis(20));
            return Ok(());
        }
        // As a panic, but without its message, which has the number of the thread.
        std::panic::resume_unwind(Box::new("a mistake of the test, on purpose"))
    };
    assert!(at_once(AT_ONCE, (0..AT_ONCE * 2).collect(), act).is_err());
}

#[test]
fn sto_4_1_no_last_name_is_given_before_everything_is_flushed() {
    let whole = many();
    let least = flushes_at_once().min(2);
    for order in 0..3 {
        let place = whole.again();
        let disk = Watched::new(&place.disk, order);
        let made = place.back_up_on(disk.clone(), KEY, "backup", Damage::Stops);
        assert!(made.is_ok());
        assert!((least..=flushes_at_once()).contains(&disk.most()));
        drop(place.verify("backup").unwrap());
        // Nothing depends on what nobody flushed.
        let place = place.with(place.disk.after_a_cut(Left::Nothing));
        drop(place.verify("backup").unwrap());
        let disk = Watched::new(&place.disk, order);
        restore_on(&place, disk.clone()).unwrap();
        assert!((least..=flushes_at_once()).contains(&disk.most()));
        assert!(place.state("storage") == place.state("backup"));
    }
}

/// Whichever it is, also in the last round and in that of the folders.
#[test]
fn sto_4_1_if_one_fails_nothing_is_deleted_until_the_others_have_ended() {
    let whole = many();
    let before = whole.state("storage");
    let mut failures = [0; 2];
    for calls in (0..).step_by(13) {
        let place = whole.again();
        let once = Fault::Once(calls, ErrorKind::Other);
        let disk = Watched::new(&place.disk, calls as u64);
        place.disk.put(once);
        let made = place.back_up_on(disk.clone(), KEY, "backup", Damage::Stops);
        disk.most();
        if made.is_err() {
            failures[0] += 1;
            assert!(!place.has("backup"), "{calls} calls");
        }
        let has_failed = place.disk.failed();
        place.disk.put(Fault::None);
        if made.is_err() {
            assert!(place.back_up(Damage::Stops).is_ok());
        }
        let disk = Watched::new(&place.disk, calls as u64);
        place.disk.put(once);
        let restored = restore_on(&place, disk.clone());
        disk.most();
        place.disk.put(Fault::None);
        if restored.is_err() {
            failures[1] += 1;
        }
        drop(open_as(&place.at("storage"), place.disk.clone(), KEY, NEXT_YEAR).unwrap());
        assert!(place.state("storage") == before, "{calls} calls");
        if !has_failed {
            break;
        }
    }
    assert!(failures.iter().all(|count| *count > 5), "{failures:?}");
}

/// The cuts of `backup_cuts` and of `restore_cuts`, with flushes that end in other orders.
#[test]
fn sto_4_11_a_cut_among_flushes_in_any_order_leaves_a_whole_state() {
    let whole = Place::empty();
    let store = whole.open_at(TODAY);
    for id in ["a", "b", "c"] {
        written(&store, id, 0, &Owner::Company, SAID);
    }
    drop(store);
    assert!(whole.back_up(Damage::Stops).is_ok());
    let old = whole.state("storage");
    let store = whole.open_at(TODAY);
    written(&store, "a", 1, &Owner::Company, SAID);
    drop(store);
    let new = whole.state("storage");
    let mut found = [0; 2];
    for (order, calls) in (0..3).flat_map(|order| (0..90).map(move |calls| (order, calls))) {
        let place = whole.again();
        place.disk.put(Fault::Cut(calls));
        let disk = Watched::new(&place.disk, order);
        let made = place.back_up_on(disk, KEY, "apart", Damage::Stops);
        for left in Left::ALL {
            let place = place.with(place.disk.after_a_cut(left));
            let has_index = place.has("apart/backup.json");
            assert!(has_index || made.is_err(), "{order}, {calls}, {left:?}");
            if has_index {
                drop(place.verify("apart").unwrap());
            }
        }
        let place = whole.again();
        place.disk.put(Fault::Cut(calls));
        let is_done = restore_on(&place, Watched::new(&place.disk, order)).is_ok();
        for left in Left::ALL {
            let when = format!("{order}, {calls} calls, {left:?}");
            let disk = place.disk.after_a_cut(left);
            let opened = open_as(&place.at("storage"), disk.clone(), KEY, NEXT_YEAR);
            assert_eq!(opened.unwrap().closed, [], "{when}");
            let state = state_on(&disk, &place.at("storage"));
            assert!(state == old || (state == new && !is_done), "{when}");
            found[usize::from(state == old)] += 1;
            let left = paths_on(&disk, &place.at("storage"));
            assert!(!left.iter().any(|path| path.contains(".tmp-")), "{when}");
        }
    }
    assert!(found.iter().all(|count| *count > 20), "{found:?}");
}
