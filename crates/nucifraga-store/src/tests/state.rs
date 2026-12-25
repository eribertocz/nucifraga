//! A storage of two years for the tests of backups, all of it invented, and what is done with it. It is in a disk in memory: a
//! true flush is most of what these tests would take.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use nucifraga_contracts::Shape;
use nucifraga_contracts::types::backup_1::Backup;
use nucifraga_ports::doubles::FixedClock;
use nucifraga_ports::{Content, Owner, Store, StoredPath};

use super::forgetful::{Fault, ForgetfulDisk, Left};
use super::invented::{Chance, KEY, Scratch, instant, key, paths_on};
use super::owned::{
    BLOB, SAID, TODAY, ana, blob, contents, conversation, kept, open_as, talk, written,
};
use crate::{
    BackupFailure, BackupOrder, Damage, Directory, Disk, Made, Outside, Verified, VerifyFailure,
    back_up, layout, verify,
};

pub(super) const NEXT_YEAR: &str = "2027-12-23T10:00:00.000Z";

/// Of which each one says what `expected` gives.
const STREAMS: [&str; 5] = ["clear", "company", "words", "c1", "c2"];

/// The company has two keys, and the first one is no longer in use.
pub(super) const OLD_COMPANY: &str = "keys/_/company-1798020000";
pub(super) const COMPANY: &str = "keys/_/company-1829556000";
pub(super) const PERSON: &str = "keys/ana/person-1798020000";
/// One with content under it.
pub(super) const TALK: &str = "keys/ana/c1";

/// A folder of a test with the storage in `storage`.
pub(super) struct Place {
    pub(super) disk: ForgetfulDisk,
    pub(super) scratch: Arc<Scratch>,
}

impl Place {
    /// With streams of all kinds of owners, a blob of a conversation, and a conversation that is over.
    pub(super) fn new() -> Self {
        let place = Self::empty();
        for (now, numbers) in [(TODAY, [0, 1]), (NEXT_YEAR, [2, 3])] {
            let store = place.open_at(now);
            for number in numbers {
                for (id, owner) in [
                    ("clear", Owner::Nobody),
                    ("company", Owner::Company),
                    ("words", Owner::Person(ana(None))),
                    ("c1", talk()),
                ] {
                    written(&store, id, number, &owner, SAID);
                }
            }
            if now == TODAY {
                kept(&store, "c1", &talk());
                kept(&store, "company", &Owner::Company);
                written(&store, "c2", 0, &Owner::Person(ana(Some("c2"))), SAID);
                store.destroy(&ana(Some("c2"))).unwrap();
            }
        }
        place
    }

    /// Somebody else, who looks at the same disk.
    pub(super) fn again_on_the_same_disk(&self) -> Self {
        self.with(self.disk.clone())
    }

    /// With the folder of the storage, for the locks, which are of the true system.
    pub(super) fn empty() -> Self {
        let scratch = Arc::new(Scratch::new());
        for folder in ["storage", "apart"] {
            fs::create_dir(scratch.path().join(folder)).unwrap();
        }
        let disk = ForgetfulDisk::over(scratch.path(), Fault::None);
        Self { disk, scratch }
    }

    /// Another one that is the same, in the same folder: to make each one from nothing would be most of what a test takes.
    pub(super) fn again(&self) -> Self {
        self.with(self.disk.after_a_cut(Left::Everything))
    }

    /// The same with another disk, as what a cut leaves.
    pub(super) fn with(&self, disk: ForgetfulDisk) -> Self {
        let scratch = Arc::clone(&self.scratch);
        Self { disk, scratch }
    }

    pub(super) fn at(&self, path: &str) -> PathBuf {
        self.scratch.path().join(path)
    }

    pub(super) fn open_at(&self, now: &str) -> Directory {
        let opened = open_as(&self.at("storage"), self.disk.clone(), KEY, now);
        opened.unwrap().directory
    }

    pub(super) fn read(&self, path: &str) -> Vec<u8> {
        self.disk.read(&self.at(path)).unwrap()
    }

    /// Somebody else writes a file, with the folders that lead to it.
    pub(super) fn write(&self, path: &str, content: impl AsRef<[u8]>) {
        let folder = self.at(path);
        let above: Vec<&Path> = folder.ancestors().skip(1).collect();
        for folder in above
            .into_iter()
            .rev()
            .filter(|one| one.starts_with(self.scratch.path()))
        {
            if self.disk.look(folder).is_err() {
                self.disk.make_folder(folder).unwrap();
                self.disk.flush_folder(folder.parent().unwrap()).unwrap();
            }
        }
        self.disk.write(&self.at(path), content);
    }

    /// Changes one byte in the middle of a file, as a disk that fails.
    pub(super) fn harm(&self, path: &str) {
        let mut content = self.read(path);
        let middle = content.len() / 2;
        content[middle] ^= 1;
        self.write(path, content);
    }

    pub(super) fn back_up(&self, damage: Damage) -> Result<Made, BackupFailure> {
        self.back_up_on(self.disk.clone(), KEY, "backup", damage)
    }

    pub(super) fn back_up_on(
        &self,
        disk: impl Disk + 'static,
        byte: u8,
        destination: &str,
        damage: Damage,
    ) -> Result<Made, BackupFailure> {
        let order = BackupOrder {
            storage: self.at("storage"),
            key: &key(byte),
            destination: self.at(destination),
            damage,
        };
        back_up(&order, outside(disk))
    }

    pub(super) fn verify(&self, backup: &str) -> Result<Verified, VerifyFailure> {
        verify(&self.at(backup), Box::new(self.disk.clone()))
    }

    pub(super) fn index(&self, backup: &str) -> Backup {
        Backup::read(&self.read(&format!("{backup}/backup.json"))).unwrap()
    }

    /// What a backup has to hold of a storage, by its path: all but what is only of a directory.
    pub(super) fn state(&self, folder: &str) -> BTreeMap<String, Vec<u8>> {
        state_on(&self.disk, &self.at(folder))
    }

    /// Whether there is something with this name.
    pub(super) fn has(&self, path: &str) -> bool {
        self.disk.look(&self.at(path)).is_ok()
    }
}

pub(super) fn outside(disk: impl Disk + 'static) -> Outside {
    Outside {
        disk: Box::new(disk),
        clock: Box::new(FixedClock::at(instant(NEXT_YEAR))),
        randomness: Box::new(Chance),
    }
}

/// Every file of a state, by its path.
pub(super) fn state_on(disk: &dyn Disk, folder: &Path) -> BTreeMap<String, Vec<u8>> {
    let known = ["format", "installation", "streams/", "blobs/", "keys/"];
    let files = paths_on(disk, folder).into_iter();
    let files = files.filter(|path| known.iter().any(|start| path.starts_with(start)));
    files
        .map(|path| (path.clone(), disk.read(&folder.join(&path)).unwrap()))
        .collect()
}

/// All that `Place::new` wrote opens, and what was destroyed stays so.
pub(super) fn everything_opens(store: &Directory, when: &str) {
    for id in STREAMS {
        let said = contents(store, id).unwrap();
        let expected = match id {
            "c2" => vec![Content::Destroyed],
            _ => vec![Content::Readable(SAID.to_owned()); 4],
        };
        assert!(said == expected, "{when}: {id}: {said:?}");
    }
    for id in ["c1", "company"] {
        let folder = layout::blobs(&conversation(id));
        let names = store.files.names(&folder).unwrap();
        let [name] = names.as_slice() else {
            panic!("{when}: {names:?}")
        };
        let name = nucifraga_contracts::Hash::ours(name).unwrap();
        let read = blob(store, id, &name).unwrap();
        assert!(read == Some(Content::Readable(BLOB.to_vec())), "{when}");
    }
}

pub(super) fn texts(paths: &[StoredPath]) -> Vec<&str> {
    paths.iter().map(StoredPath::as_str).collect()
}
