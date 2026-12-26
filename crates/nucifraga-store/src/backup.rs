//! A backup: a faithful copy of all that is kept, made while the service runs or not, that says what was damaged (STO-4.1,
//! STO-4.12, STO-4.15).

use std::collections::BTreeSet;
use std::io;

use nucifraga_contracts::UtcInstant;
use nucifraga_ports::{StoreFailure, StoredPath, StreamName};

use crate::begin::{self, InstallationId};
use crate::change::is_ours;
use crate::cipher::InstallationKey;
use crate::copy::Copy;
use crate::cut::{Cut, cut};
use crate::deletion::is_gone;
use crate::files::{Files, found};
use crate::index::{Contents, ItsPath};
use crate::layout::{self, CHANGING, COPYING, FORMAT, HASH_OF_INDEX, INDEX, INSTALLATION};
use crate::lock::Lock;
use crate::objects::{self, Held, Look, Object, Weight};
use crate::of_nobody::of_nobody;
use crate::orders::{BackupFailure, BackupOrder, Made, Unfit};
use crate::refusal::{is_strange, refused, unavailable};
use crate::shown_path::shown_path;
use crate::summed::line;
use crate::{Damage, OpenFailure, Outside};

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
    // Also before the lock, whose file is not made where there is no storage. What is damaged is told once nobody moves it.
    if let Ok(cut) = cut(&files) {
        admits_a_copy(&files, cut.as_ref())?;
    }
    let _shared = Lock::share(&files, COPYING).map_err(OpenFailure::from)?;
    admits_a_copy(&files, cut(&files).map_err(OpenFailure::from)?.as_ref())?;
    match begin::check_essential_keys(&files, order.key) {
        // It is told later, with the rest and by its path.
        Ok(())
        | Err(OpenFailure::Damaged(_) | OpenFailure::Refused(_) | OpenFailure::Unavailable) => {}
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
        let left = backing.copy.undo();
        if is_made {
            // It stays if something is left, also of somebody else who has written there meanwhile. An empty one harms nobody.
            let removed = destination.disk.remove_folder(&destination.storage);
            removed.unwrap_or_default();
        }
        if left.is_empty() {
            return reason;
        }
        let files = left.iter().filter_map(|path| shown_path(path));
        BackupFailure::Left {
            reason: Box::new(reason),
            files: files.collect(),
        }
    })
}

/// Whether nothing was left half done in the storage (STO-4.11, FMT-5.4).
fn admits_a_copy(files: &Files, cut: Option<&Cut>) -> Result<(), BackupFailure> {
    if cut.is_some() {
        return Err(OpenFailure::RestoreHalfDone.into());
    }
    is_ours(files).map_err(|failure| match failure {
        // It is there, and it is only this that the disk does not give.
        OpenFailure::Refused(path) if files.is_there().is_ok() => {
            BackupFailure::Unfit(vec![Unfit::RefusedEssential(path)])
        }
        failure => failure.into(),
    })?;
    match found(files.disk.look(&files.at(CHANGING))).map_err(unavailable)? {
        Some(_) => Err(OpenFailure::KeyHalfChanged.into()),
        None => Ok(()),
    }
}

/// Whether it was made.
fn make_destination(destination: &Files) -> Result<bool, BackupFailure> {
    let is_there = found(destination.disk.look(&destination.storage))?.is_some();
    if is_there && !is_empty(destination)? {
        return Err(BackupFailure::NotEmpty);
    }
    let made = begin::make(destination);
    if made.is_err() && !is_there {
        // The reason goes first. It may not have been made.
        let removed = destination.disk.remove_folder(&destination.storage);
        removed.unwrap_or_default();
    }
    made?;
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
        let made = self.end(at, &left_out)?;
        Ok(Made {
            not_copied: of_nobody(files),
            ..made
        })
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
            Held::Refused if weight == Weight::Everything => Unfit::RefusedEssential,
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
        let listed = self.problems.iter();
        let listed: BTreeSet<ItsPath> = listed
            .filter_map(|problem| problem.listed.clone())
            .collect();
        let damaged = listed.len();
        let index = Contents {
            at,
            written: self.copy.written(),
            installation: self.installation.as_ref(),
            damaged: listed,
            left_out,
        };
        let index = index.canonical().ok_or(StoreFailure::Unavailable)?;
        let hash = line(&index);
        self.copy.put_last(HASH_OF_INDEX, hash.as_bytes())?;
        self.copy.put_last(INDEX, &index)?;
        let written = self.copy.written().values();
        let of_index =
            [index.len(), hash.len()].map(|length| length.try_into().unwrap_or(u64::MAX));
        let sizes = written.map(|file| file.size.get().unsigned_abs());
        let size = sizes.chain(of_index).fold(0, u64::saturating_add);
        Ok(Made {
            size,
            damaged,
            not_copied: Vec::new(),
        })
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
            Err(match refused(&layout::stream(stream))(failure) {
                StoreFailure::Refused(path) => BackupFailure::Unfit(vec![Unfit::Refused(path)]),
                failure => failure.into(),
            })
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
