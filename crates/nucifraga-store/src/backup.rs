//! A backup: a faithful copy of all that is kept, made while the service runs or not, that says what was damaged (STO-4.1,
//! STO-4.12, STO-4.15).

use std::collections::BTreeSet;
use std::io::{self, ErrorKind};
use std::path::PathBuf;

use nucifraga_contracts::{Shape, UtcInstant};
use nucifraga_ports::{StoreFailure, StoredPath, StreamName};

use crate::begin::{self, InstallationId};
use crate::change::is_ours;
use crate::cipher::InstallationKey;
use crate::copy::Copy;
use crate::deletion::is_gone;
use crate::files::{Files, found};
use crate::index::{Contents, ItsPath};
use crate::layout::{self, CHANGING, COPYING, FORMAT, HASH_OF_INDEX, INDEX, INSTALLATION};
use crate::lock::Lock;
use crate::objects::{self, Held, Look, Object, Weight};
use crate::refusal::{is_full, is_strange, refused, unavailable};
use crate::summed::line;
use crate::{Damage, OpenFailure, Outside, half_done};

/// What is copied, and where.
pub struct BackupOrder<'a> {
    /// Where the storage is.
    pub storage: PathBuf,
    /// The key with which it was written.
    pub key: &'a InstallationKey,
    /// An empty folder, or one that does not exist and is made.
    pub destination: PathBuf,
    /// What is done with what is damaged.
    pub damage: Damage,
}

/// A backup that is complete.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Made {
    /// How many bytes it has.
    pub size: u64,
    /// How many things of it were damaged.
    pub damaged: usize,
}

/// Why there is no backup. What had been written of it was deleted, unless `Left` says something else.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BackupFailure {
    /// The storage does not let itself be copied.
    Storage(OpenFailure),
    /// These cannot be copied, and the backup would not be a faithful copy.
    Unfit(Vec<Unfit>),
    /// The destination has something.
    NotEmpty,
    /// There is no room in the destination.
    Full,
    /// The destination is not written.
    Destination,
    /// It was not made for this reason, and what had been written could not be deleted whole.
    Left(Box<BackupFailure>),
}

/// Something that cannot be copied as it should be.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Unfit {
    /// It is damaged, and without it no backup serves.
    Essential(StoredPath),
    /// It is damaged.
    Damaged(StoredPath),
    /// The disk does not give it, which may pass.
    Refused(StoredPath),
}

impl From<OpenFailure> for BackupFailure {
    fn from(failure: OpenFailure) -> Self {
        Self::Storage(failure)
    }
}

impl From<StoreFailure> for BackupFailure {
    fn from(failure: StoreFailure) -> Self {
        match failure {
            StoreFailure::Refused(path) => Self::Unfit(vec![Unfit::Refused(path)]),
            failure => Self::Storage(failure.into()),
        }
    }
}

/// The failure of whoever writes in the destination.
impl From<io::Error> for BackupFailure {
    fn from(failure: io::Error) -> Self {
        if is_full(&failure) {
            Self::Full
        } else {
            Self::Destination
        }
    }
}

/// Copies a storage, which may be in use.
///
/// # Errors
///
/// Those of `BackupFailure`.
pub fn back_up(order: &BackupOrder<'_>, outside: Outside) -> Result<Made, BackupFailure> {
    let files = Files {
        storage: order.storage.clone(),
        sign: FORMAT,
        disk: outside.disk.into(),
        randomness: outside.randomness.into(),
    };
    files.disk.names(&files.storage).map_err(unavailable)?;
    // Also before the lock, whose file is not made where there is no storage.
    admits_a_copy(&files)?;
    let _shared = Lock::share(&files, COPYING)?;
    admits_a_copy(&files)?;
    match begin::check_essential_keys(&files, order.key) {
        // It is told later, with the rest.
        Ok(()) | Err(OpenFailure::Damaged(_)) => {}
        closed => closed?,
    }
    let at = outside.clock.now();
    let destination = files.elsewhere(order.destination.clone(), "");
    let is_made = make_destination(&destination)?;
    let mut backing = Backing {
        damage: order.damage,
        copy: Copy::new(destination.clone()),
        problems: Vec::new(),
        installation: None,
    };
    let made = backing.whole(&files, order.key, &at);
    made.map_err(|reason| {
        let undone = backing.copy.undo();
        let removed = undone.and_then(|()| {
            if !is_made {
                return Ok(());
            }
            match destination.disk.remove_folder(&destination.storage) {
                // Somebody else has written there meanwhile, and that is not ours.
                Err(full) if full.kind() == ErrorKind::DirectoryNotEmpty => Ok(()),
                removed => removed,
            }
        });
        told_with(reason, &removed)
    })
}

/// The reason, and whether what had been written could not be deleted.
fn told_with(reason: BackupFailure, removed: &io::Result<()>) -> BackupFailure {
    match removed {
        Ok(()) => reason,
        Err(_) => BackupFailure::Left(Box::new(reason)),
    }
}

/// Whether nothing was left half done in the storage (STO-4.11, FMT-5.4).
fn admits_a_copy(files: &Files) -> Result<(), OpenFailure> {
    if half_done::is_cut(files)? {
        return Err(OpenFailure::RestoreHalfDone);
    }
    is_ours(files)?;
    match found(files.disk.look(&files.at(CHANGING)))? {
        Some(_) => Err(OpenFailure::KeyHalfChanged),
        None => Ok(()),
    }
}

/// Whether it was made.
fn make_destination(destination: &Files) -> Result<bool, BackupFailure> {
    let is_there = found(destination.disk.look(&destination.storage))?.is_some();
    if is_there && !is_empty(destination)? {
        return Err(BackupFailure::NotEmpty);
    }
    begin::make(destination).map_err(|reason| {
        let removed = if is_there {
            Ok(())
        } else {
            match found(destination.disk.look(&destination.storage)) {
                Ok(None) => Ok(()),
                _ => destination.disk.remove_folder(&destination.storage),
            }
        };
        told_with(reason.into(), &removed)
    })?;
    Ok(!is_there)
}

/// A folder that only has what the system puts in the first level of a disk is empty.
pub(crate) fn is_empty(files: &Files) -> io::Result<bool> {
    let names = files.disk.names(&files.storage)?;
    Ok(names.iter().all(|name| name == layout::OF_THE_SYSTEM))
}

/// What is wrong in one thing, and the streams with which it goes.
struct Problem {
    of: Vec<StreamName>,
    unfit: Unfit,
    /// How the index says it, if it stays as it is.
    listed: Option<ItsPath>,
}

/// A backup while it is made.
struct Backing {
    damage: Damage,
    copy: Copy,
    problems: Vec<Problem>,
    /// The identifier that it has.
    installation: Option<InstallationId>,
}

impl Backing {
    fn whole(
        &mut self,
        files: &Files,
        key: &InstallationKey,
        at: &UtcInstant,
    ) -> Result<Made, BackupFailure> {
        let streams = objects::streams(files)?;
        let mut look = Look::new(files, Some(key));
        for stream in &streams {
            self.stream(&mut look, stream)?;
        }
        for stream in &streams {
            look.blobs(stream, &mut |object| self.see(object))?;
        }
        look.keys(&mut |object| self.see(object))?;
        // Last, because a newer version writes its number before anything else.
        begin::format(files)?;
        look.first_level(&mut |object| self.see(object))?;
        let mut left_out = BTreeSet::new();
        for stream in &streams {
            if self.is_known_over(files, stream)? {
                self.copy.take_out(&layout::stream(stream))?;
                self.copy.take_out(&layout::blobs(stream))?;
                left_out.insert(stream.clone());
            }
        }
        self.end(at, &left_out)
    }

    /// If something is wrong it is looked at again from its beginning: the stream may have been deleted and have begun again
    /// meanwhile.
    fn stream(&mut self, look: &mut Look<'_>, stream: &StreamName) -> Result<(), BackupFailure> {
        let before = self.problems.len();
        look.stream(stream, &mut |object| self.see(object))?;
        if self.problems.len() > before {
            self.problems.truncate(before);
            self.copy.take_out(&layout::stream(stream))?;
            look.stream(stream, &mut |object| self.see(object))?;
        }
        Ok(())
    }

    /// Copies what is right, and what is damaged as it is if it has to stay. In the place of what the disk does not give goes
    /// an empty file, which is damaged too.
    fn see(&mut self, object: Object) -> Result<(), BackupFailure> {
        let Object {
            path,
            of,
            weight,
            held,
        } = object;
        let unfit: fn(StoredPath) -> Unfit = match &held {
            Held::Whole(content) => {
                if path == INSTALLATION {
                    self.installation = begin::identifier(content);
                }
                return Ok(self.copy.put(path, content)?);
            }
            Held::Refused => Unfit::Refused,
            _ if weight == Weight::Everything => Unfit::Essential,
            _ => Unfit::Damaged,
        };
        // What the index does not admit cannot be told there, so it cannot stay.
        let listed = ItsPath::as_it_came(path.clone()).ok();
        let listed = listed.filter(|_| weight == Weight::Itself && self.damage == Damage::Stays);
        let told = StoredPath::ours(&path).map_err(|_| StoreFailure::Unavailable)?;
        let stays = listed.is_some();
        self.problems.push(Problem {
            of,
            unfit: unfit(told),
            listed,
        });
        match held {
            Held::Damaged(content) if stays => Ok(self.copy.put(path, &content)?),
            Held::Strange | Held::Refused if stays => Ok(self.copy.put(path, b"")?),
            _ => Ok(()),
        }
    }

    /// Ends it, unless something prevents it: the index is the last file.
    fn end(
        &mut self,
        at: &UtcInstant,
        left_out: &BTreeSet<StreamName>,
    ) -> Result<Made, BackupFailure> {
        // Whatever was found in what was being deleted says nothing.
        self.problems.retain(|problem| {
            problem.of.is_empty() || !problem.of.iter().all(|one| left_out.contains(one))
        });
        let unfit = self
            .problems
            .iter()
            .filter(|problem| problem.listed.is_none());
        let unfit: BTreeSet<Unfit> = unfit.map(|problem| problem.unfit.clone()).collect();
        if !unfit.is_empty() {
            return Err(BackupFailure::Unfit(unfit.into_iter().collect()));
        }
        self.copy.flush()?;
        let damaged = self.problems.iter();
        let damaged = damaged.filter_map(|problem| problem.listed.clone());
        let index = Contents {
            at,
            written: self.copy.written(),
            installation: self.installation.as_ref(),
            damaged: damaged.collect(),
            left_out,
        };
        let index = index.document();
        let index = index.map_err(|_| StoreFailure::Unavailable)?;
        let damaged = index.damaged.items().len();
        let index = index.to_json().canonical();
        let hash = line(&index);
        self.copy.put_last(HASH_OF_INDEX, hash.as_bytes())?;
        self.copy.put_last(INDEX, &index)?;
        let written = self.copy.written().values();
        let of_index =
            [index.len(), hash.len()].map(|length| length.try_into().unwrap_or(u64::MAX));
        let sizes = written.map(|file| file.size.get().unsigned_abs());
        let size = sizes.chain(of_index).fold(0, u64::saturating_add);
        Ok(Made { size, damaged })
    }

    /// The same as `is_over`. If the storage does not say it, that is told, unless the same is already told of something in it:
    /// then it stays as it is.
    fn is_known_over(&self, files: &Files, stream: &StreamName) -> Result<bool, BackupFailure> {
        self.is_over(files, stream).or_else(|failure| {
            let is_told = |problem: &Problem| {
                problem.of.contains(stream) && matches!(problem.unfit, Unfit::Refused(_))
            };
            if self.problems.iter().any(is_told) {
                files.is_there().map_err(unavailable)?;
                return Ok(false);
            }
            Err(refused(&layout::stream(stream))(failure).into())
        })
    }

    /// Whether a stream was deleted, or is being deleted: with its mark or without its folder. One that has no events yet has
    /// only that of its blobs.
    fn is_over(&self, files: &Files, stream: &StreamName) -> io::Result<bool> {
        let [events, blobs] = [layout::stream(stream), layout::blobs(stream)];
        // Something else in its place is damage, and stays.
        let or_strange = |is_there: io::Result<bool>| match is_there {
            Err(failure) if is_strange(&failure) => Ok(None),
            is_there => is_there.map(Some),
        };
        Ok(match or_strange(files.has_folder(&events))? {
            None => false,
            Some(true) => is_gone(files, stream)?,
            Some(false) => {
                self.copy.has(&events) || or_strange(files.has_folder(&blobs))? == Some(false)
            }
        })
    }
}
