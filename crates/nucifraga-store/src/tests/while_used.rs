//! A backup while others write, begin and delete, at each moment of it (STO-4.15).

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use nucifraga_ports::{Content, Owner, Store, StoreFailure};

use super::forgetful::ForgetfulDisk;
use super::invented::KEY;
use super::owned::{SAID, ana, contents, conversation, kept, open_as, talk, written};
use super::state::{NEXT_YEAR, Place, state_on};
use crate::objects::{Held, Look, Object};
use crate::verify::of_backup;
use crate::{BackupFailure, Created, Damage, Directory, Disk, OpenFailure, Thing};

pub(super) type Act = Box<dyn FnOnce() + Send>;

/// The disk of whoever makes the backup. After so many of its calls, somebody else does something.
#[derive(Clone)]
pub(super) struct Meanwhile {
    disk: Arc<dyn Disk>,
    act: Arc<Mutex<(usize, Option<Act>)>>,
}

impl Meanwhile {
    pub(super) fn new(disk: impl Disk + 'static, calls: usize, act: Act) -> Self {
        let act = Arc::new(Mutex::new((calls, Some(act))));
        let disk = Arc::new(disk);
        Self { disk, act }
    }

    pub(super) fn has_acted(&self) -> bool {
        self.act.lock().unwrap().1.is_none()
    }

    fn disk(&self) -> &dyn Disk {
        let mut turn = self.act.lock().unwrap();
        if turn.0 == 0 {
            if let Some(act) = turn.1.take() {
                act();
            }
        } else {
            turn.0 = turn.0.saturating_sub(1);
        }
        &*self.disk
    }
}

impl Disk for Meanwhile {
    fn create(&self, path: &Path, content: &[u8]) -> io::Result<Created> {
        self.disk().create(path, content)
    }

    fn flush(&self, file: Created) -> io::Result<()> {
        self.disk().flush(file)
    }

    fn flush_file(&self, path: &Path) -> io::Result<()> {
        self.disk().flush_file(path)
    }

    fn link(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.disk().link(from, to)
    }

    fn replace(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.disk().replace(from, to)
    }

    fn move_to(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.disk().move_to(from, to)
    }

    fn remove(&self, path: &Path) -> io::Result<()> {
        self.disk().remove(path)
    }

    fn make_folder(&self, path: &Path) -> io::Result<()> {
        self.disk().make_folder(path)
    }

    fn remove_folder(&self, path: &Path) -> io::Result<()> {
        self.disk().remove_folder(path)
    }

    fn flush_folder(&self, path: &Path) -> io::Result<()> {
        self.disk().flush_folder(path)
    }

    fn names(&self, path: &Path) -> io::Result<Vec<OsString>> {
        self.disk().names(path)
    }

    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        self.disk().read(path)
    }

    fn target(&self, path: &Path) -> io::Result<Option<PathBuf>> {
        self.disk().target(path)
    }

    fn look(&self, path: &Path) -> io::Result<Thing> {
        self.disk().look(path)
    }
}

/// What somebody does while the backup is made: with a stream that was there, with one that begins, and with one that goes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Meddling {
    Writes,
    Begins,
    /// First its key, and then the stream.
    Deletes,
    /// It is deleted and begins again with the same name.
    BeginsAgain,
}

impl Meddling {
    fn act(self, store: &Directory) {
        match self {
            Self::Writes => {
                written(store, "c1", 1, &talk(), SAID);
                kept(store, "c1", &talk());
                written(store, "c1", 2, &talk(), SAID);
            }
            Self::Begins => {
                kept(store, "new", &Owner::Person(ana(Some("new"))));
                written(store, "new", 0, &Owner::Person(ana(Some("new"))), SAID);
            }
            Self::Deletes => {
                store.destroy(&ana(Some("c1"))).unwrap();
                store.delete(&conversation("c1")).unwrap();
            }
            Self::BeginsAgain => {
                store.delete(&conversation("c1")).unwrap();
                for number in 0..3 {
                    written(store, "c1", number, &Owner::Company, "again");
                }
            }
        }
    }
}

/// Small: it is copied once for each call.
fn before() -> Place {
    let place = Place::empty();
    let store = place.open_at(NEXT_YEAR);
    written(&store, "c1", 0, &talk(), SAID);
    kept(&store, "c1", &talk());
    written(&store, "words", 0, &Owner::Person(ana(None)), SAID);
    drop(store);
    place
}

/// The copy, opened as a storage.
fn copied(place: &Place) -> Directory {
    for (path, content) in state_on(&place.disk, &place.at("backup")) {
        place.write(&format!("apart/{path}"), content);
    }
    let opened = open_as(&place.at("apart"), place.disk.clone(), KEY, NEXT_YEAR).unwrap();
    assert_eq!(opened.closed, []);
    opened.directory
}

#[test]
fn sto_4_15_whatever_is_done_meanwhile_the_backup_serves_and_each_stream_is_one_that_it_was() {
    let whole = before();
    for meddling in [
        Meddling::Writes,
        Meddling::Begins,
        Meddling::Deletes,
        Meddling::BeginsAgain,
    ] {
        for calls in 0.. {
            let place = whole.again();
            let store = place.open_at(NEXT_YEAR);
            let act = Box::new(move || meddling.act(&store));
            let disk = Meanwhile::new(place.disk.clone(), calls, act);
            let made = place.back_up_on(disk.clone(), KEY, "backup", Damage::Stops);
            let when = format!("{meddling:?}, {calls} calls");
            assert_eq!(made.map(|made| made.damaged), Ok(0), "{when}");
            drop(place.verify("backup").unwrap());
            let index = place.index("backup");
            let left_out: Vec<&str> = index
                .left_out
                .items()
                .iter()
                .map(|path| path.as_str())
                .collect();
            let said = Content::Readable(SAID.to_owned());
            let copy = copied(&place);
            let says = |id| contents(&copy, id).unwrap();
            // What was finished before is there.
            assert!(says("words") == vec![said.clone()], "{when}");
            let found = says("c1");
            let again = Content::Readable("again".to_owned());
            let is_one = match meddling {
                Meddling::Begins => found == vec![said.clone()],
                Meddling::Writes => (1..=3).any(|count| found == vec![said.clone(); count]),
                // It was deleted before it was looked for, or after it was looked for again.
                Meddling::Deletes if left_out.is_empty() => {
                    found.is_empty() || found == vec![said.clone()]
                }
                Meddling::Deletes => found.is_empty() && left_out == ["streams/conversation/c1"],
                Meddling::BeginsAgain => found == vec![said.clone()] || found == vec![again; 3],
            };
            assert!(is_one, "{when}: {found:?}");
            if meddling == Meddling::Begins {
                let new = says("new");
                assert!(new.is_empty() || new == vec![said], "{when}: {new:?}");
            }
            let has_files = place.state("backup").keys().any(|path| {
                let path = path
                    .trim_start_matches("streams")
                    .trim_start_matches("blobs");
                path.starts_with("/conversation/c1/")
            });
            assert_eq!(has_files, !found.is_empty(), "{when}");
            if !disk.has_acted() {
                assert!(calls > 100);
                break;
            }
        }
    }
}

/// A deletion that is cut after each of its steps, and a backup of what is left (FMT-3.4).
#[test]
fn sto_4_15_a_stream_whose_deletion_was_cut_is_left_out_or_has_no_key() {
    let whole = before();
    use super::forgetful::Fault;
    let mut kinds = [0; 2];
    for steps in 0.. {
        let place = whole.again();
        let store = place.open_at(NEXT_YEAR);
        place.disk.put(Fault::Cut(steps));
        let ended = store
            .destroy(&ana(Some("c1")))
            .and_then(|()| store.delete(&conversation("c1")));
        place.disk.put(Fault::None);
        drop(store);
        let made = place.back_up(Damage::Stops).unwrap();
        assert_eq!(made.damaged, 0);
        drop(place.verify("backup").unwrap());
        let index = place.index("backup");
        let is_left_out = !index.left_out.items().is_empty();
        let found = contents(&copied(&place), "c1").unwrap();
        kinds[usize::from(is_left_out)] += 1;
        if is_left_out {
            assert_eq!(
                index.left_out.items()[0].as_str(),
                "streams/conversation/c1"
            );
            assert!(found.is_empty());
        } else if place
            .state("storage")
            .keys()
            .any(|path| path.starts_with("streams/conversation/c1/"))
        {
            let one = [Content::Destroyed, Content::Readable(SAID.to_owned())];
            assert!(
                found.len() == 1 && one.contains(&found[0]),
                "{steps}: {found:?}"
            );
        } else {
            assert!(found.is_empty());
        }
        if ended.is_ok() {
            break;
        }
    }
    assert!(kinds[0] > 3 && kinds[1] > 3, "{kinds:?}");
}

/// A disk that is taken away in the middle: what is no longer there is never taken for deleted nor for damaged.
#[test]
fn sto_4_1_a_storage_that_goes_while_it_is_copied_is_never_a_smaller_backup() {
    let whole = before();
    let state = whole.state("storage");
    for damage in [Damage::Stops, Damage::Stays] {
        let mut gone = 0;
        for calls in 0.. {
            let place = whole.again();
            let (disk, from, to) = (
                place.disk.clone(),
                place.at("storage"),
                place.at("elsewhere"),
            );
            let act = Box::new(move || disk.move_to(&from, &to).unwrap());
            let disk = Meanwhile::new(place.disk.clone(), calls, act);
            let when = format!("{damage:?}, {calls} calls");
            if place
                .back_up_on(disk.clone(), KEY, "backup", damage)
                .is_ok()
            {
                assert!(place.state("backup") == state, "{when}");
                drop(place.verify("backup").unwrap());
            } else {
                assert!(!place.has("backup"), "{when}");
                gone += 1;
            }
            if !disk.has_acted() {
                break;
            }
        }
        assert!(gone > 50, "{gone}");
    }
}

/// Of a stream that is damaged, what the folder says is followed, and it may no longer be true.
#[test]
fn sto_4_15_what_is_damaged_or_goes_meanwhile_is_told_or_left_out() {
    let whole = before();
    let store = whole.open_at(NEXT_YEAR);
    for number in 1..4 {
        written(&store, "c1", number, &talk(), SAID);
    }
    drop(store);
    whole.harm("storage/streams/conversation/c1/000000000002");
    let acts: [fn(&Directory, &ForgetfulDisk, &Path); 3] = [
        |store, _, _| store.delete(&conversation("c1")).unwrap(),
        // Two days after it was destroyed.
        |_, disk, storage| disk.remove(&storage.join("keys/ana/c1")).unwrap(),
        |_, disk, storage| {
            let batch = "streams/conversation/c1/000000000003";
            disk.remove(&storage.join(batch)).unwrap();
        },
    ];
    for (number, act) in acts.into_iter().enumerate() {
        for calls in 0.. {
            let place = whole.again();
            let store = place.open_at(NEXT_YEAR);
            let (disk, storage) = (place.disk.clone(), place.at("storage"));
            let act = Box::new(move || act(&store, &disk, &storage));
            let disk = Meanwhile::new(place.disk.clone(), calls, act);
            let made = place.back_up_on(disk.clone(), KEY, "backup", Damage::Stays);
            let when = format!("{number}, {calls} calls");
            let damaged = made
                .unwrap_or_else(|failure| panic!("{when}: {failure:?}"))
                .damaged;
            drop(place.verify("backup").unwrap());
            let is_there = place
                .state("backup")
                .keys()
                .any(|path| path.starts_with("streams/conversation/c1/"));
            assert_eq!(damaged > 0, is_there, "{when}");
            if !disk.has_acted() {
                break;
            }
        }
    }
}

/// A later version writes its number before anything else, and that is what is told.
#[test]
fn sto_4_1_a_later_version_that_begins_while_it_is_copied_is_told_as_such() {
    let whole = before();
    let mut newer = 0;
    for calls in 0.. {
        let place = whole.again();
        let (disk, format) = (place.disk.clone(), place.at("storage/format"));
        let act = Box::new(move || disk.write(&format, "nucifraga 2\n"));
        let disk = Meanwhile::new(place.disk.clone(), calls, act);
        let made = place.back_up_on(disk.clone(), KEY, "backup", Damage::Stops);
        if made.is_err() {
            assert!(!place.has("backup"));
        } else {
            assert!(place.verify("backup").is_ok());
        }
        newer += usize::from(made == Err(BackupFailure::Storage(OpenFailure::Newer)));
        if !disk.has_acted() {
            // Only between two looks at it is it something that is not known.
            assert!(newer > calls / 2, "{newer} of {calls}");
            break;
        }
    }
}

/// Two batches come to be there between the look for the next one and the list of the folder: there is no hole.
#[test]
fn sto_4_1_the_next_batch_is_looked_for_again_before_it_is_a_hole() {
    let whole = before();
    for calls in 0.. {
        let place = whole.again();
        let store = place.open_at(NEXT_YEAR);
        let act = Box::new(move || {
            for after in [1, 2] {
                written(&store, "c1", after, &talk(), SAID);
            }
        });
        let disk = Meanwhile::new(place.disk.clone(), calls, act);
        // Only once: a backup looks again at a stream where something is wrong.
        let files = of_backup(&place.at("storage"), Arc::new(disk.clone()));
        let mut looked: Vec<Held> = Vec::new();
        let mut see = |object: Object| {
            looked.push(object.held);
            Ok::<_, StoreFailure>(())
        };
        let files = files.elsewhere(place.at("storage"), "format");
        Look::new(&files, None)
            .stream(&conversation("c1"), &mut see)
            .unwrap();
        let are_whole = looked.iter().all(|held| matches!(held, Held::Whole(_)));
        assert!(
            are_whole && !looked.is_empty(),
            "{calls} calls: {}",
            looked.len()
        );
        if !disk.has_acted() {
            break;
        }
    }
}

/// The same of a whole backup. And a key that is no longer there when it is read cannot be told from one that was deleted.
#[test]
fn sto_4_12_what_comes_or_goes_between_two_looks_is_no_damage() {
    let whole = before();
    let acts: [fn(&Directory, &ForgetfulDisk, &Path); 2] = [
        |store, _, _| {
            for after in [1, 2] {
                written(store, "c1", after, &talk(), SAID);
            }
        },
        |_, disk, storage| disk.remove(&storage.join("keys/ana/c1")).unwrap(),
    ];
    for (number, act) in acts.into_iter().enumerate() {
        for calls in 0.. {
            let place = whole.again();
            let store = place.open_at(NEXT_YEAR);
            let (disk, storage) = (place.disk.clone(), place.at("storage"));
            let act = Box::new(move || act(&store, &disk, &storage));
            let disk = Meanwhile::new(place.disk.clone(), calls, act);
            let made = place.back_up_on(disk.clone(), KEY, "backup", Damage::Stops);
            let made = made.map(|made| made.damaged);
            assert_eq!(made, Ok(0), "{number}, {calls} calls");
            if !disk.has_acted() {
                break;
            }
        }
    }
}
