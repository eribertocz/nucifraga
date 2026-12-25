//! The one way of looking at all that a folder keeps and of saying what is damaged in it (STO-4.12): in the storage, also
//! while somebody writes there, and in a backup. It writes nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, ErrorKind};

use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::{Hash, Word};
use nucifraga_ports::{StoreFailure, StreamName};

use crate::begin;
use crate::cipher::InstallationKey;
use crate::closed::parts_of_blob;
use crate::files::{Files, STORAGE};
use crate::layout::{self, BLOBS, FORMAT, INSTALLATION, KeyPath, STREAMS};
use crate::refusal::{is_strange, unavailable};

/// One thing that was found, or that should be there.
pub(crate) struct Object {
    /// Where it is, inside the folder.
    pub(crate) path: String,
    /// Those with which it goes: if all of them are deleted, nothing is said of it. None, if it stays.
    pub(crate) of: Vec<StreamName>,
    pub(crate) weight: Weight,
    pub(crate) held: Held,
}

impl Object {
    /// One without which nothing works.
    pub(crate) fn essential(path: String, held: Held) -> Self {
        Self {
            path,
            of: Vec::new(),
            weight: Weight::Everything,
            held,
        }
    }

    /// One that only closes what is in it, with the streams with which it goes.
    pub(crate) fn of(streams: Vec<StreamName>, path: String, held: Held) -> Self {
        Self {
            path,
            of: streams,
            weight: Weight::Itself,
            held,
        }
    }
}

/// What is lost with it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Weight {
    /// Everything: without it nothing works.
    Everything,
    Itself,
}

/// What there is in its place.
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Held {
    /// What it has to be.
    Whole(Vec<u8>),
    /// Something that is wrong.
    Damaged(Vec<u8>),
    /// What is no file, as a folder or a pipe, which is not opened.
    Strange,
    Missing,
    /// The disk does not give it, which may pass.
    Refused,
}

/// Whether what a file holds is what it has to be.
type Judge = fn(&[u8]) -> bool;

/// Looks at everything. The batches are in `batches`, and the keys in `kept_keys`.
pub(crate) struct Look<'a> {
    pub(crate) files: &'a Files,
    /// The installation key, if it has to open those of the first level.
    pub(crate) key: Option<&'a InstallationKey>,
    /// The keys of the company that are there.
    pub(crate) there: BTreeSet<KeyPath>,
    /// Those that are named and are not, with the streams that name them.
    pub(crate) missing: BTreeMap<KeyPath, BTreeSet<StreamName>>,
    /// How many bytes each file may have, by its path. One that is longer is not read, and one that is not here is not
    /// expected. Without them, all are read.
    most: Option<BTreeMap<String, usize>>,
}

impl<'a> Look<'a> {
    pub(crate) fn new(files: &'a Files, key: Option<&'a InstallationKey>) -> Self {
        Self {
            files,
            key,
            there: BTreeSet::new(),
            missing: BTreeMap::new(),
            most: None,
        }
    }

    /// The same, where each file has a length that is known.
    pub(crate) fn within(self, most: BTreeMap<String, usize>) -> Self {
        let most = Some(most);
        Self { most, ..self }
    }

    /// The files of the first level that a backup has.
    ///
    /// # Errors
    ///
    /// The storage is gone, or those of whoever receives them.
    pub(crate) fn first_level<E: From<StoreFailure>>(
        &self,
        see: &mut impl FnMut(Object) -> Result<(), E>,
    ) -> Result<(), E> {
        let judges: [(&str, Judge); 2] = [
            (FORMAT, begin::is_ours),
            (INSTALLATION, |object| begin::identifier(object).is_some()),
        ];
        for (name, is_whole) in judges {
            let held = judged(self.read(STORAGE, name)?, is_whole);
            see(Object::essential(name.to_owned(), held))?;
        }
        Ok(())
    }

    /// The blobs of a stream.
    ///
    /// # Errors
    ///
    /// Those of `first_level`.
    pub(crate) fn blobs<E: From<StoreFailure>>(
        &mut self,
        stream: &StreamName,
        see: &mut impl FnMut(Object) -> Result<(), E>,
    ) -> Result<(), E> {
        let folder = layout::blobs(stream);
        let object = |path, held| Object::of(vec![stream.clone()], path, held);
        let names = match self.names(&folder)? {
            Listed::Names(names) => names,
            Listed::Strange(held) => return see(object(folder, held)),
            Listed::Refused => return see(object(folder, Held::Refused)),
        };
        for name in names
            .into_iter()
            .filter_map(|name| Hash::as_it_came(name).ok())
        {
            let held = self.read(&folder, name.as_str())?;
            let held = judged(held, |object| Hash::of_bytes(object) == name);
            if let Held::Whole(stored) = &held
                && let Some((Some(key), _)) = parts_of_blob(stored)
            {
                self.name_keys(stream, [key])?;
            }
            // One that is no longer there was deleted, which cannot be told from here.
            if held != Held::Missing {
                see(object(layout::blob(stream, &name), held))?;
            }
        }
        Ok(())
    }

    /// What a file holds, still without looking at whether it is right.
    ///
    /// # Errors
    ///
    /// The storage is gone.
    pub(crate) fn read(&self, folder: &str, name: &str) -> Result<Held, StoreFailure> {
        let path = || match folder {
            STORAGE => name.to_owned(),
            folder => format!("{folder}/{name}"),
        };
        let most = self.most.as_ref();
        let most = most.map_or(usize::MAX, |most| {
            most.get(&path()).copied().unwrap_or_default()
        });
        match self.files.read(folder, name, most) {
            Ok(Some(content)) => Ok(Held::Whole(content)),
            Ok(None) => Ok(Held::Missing),
            Err(failure) if is_strange(&failure) => Ok(Held::Strange),
            Err(failure) => self.still_there(&failure).map(|()| Held::Refused),
        }
    }

    pub(crate) fn names(&self, folder: &str) -> Result<Listed, StoreFailure> {
        match self.files.names(folder) {
            Ok(names) => Ok(Listed::Names(names)),
            Err(failure) if is_strange(&failure) => {
                let (above, name) = folder.rsplit_once('/').unwrap_or((STORAGE, folder));
                let held = match self.read(above, name)? {
                    Held::Whole(content) => Held::Damaged(content),
                    held => held,
                };
                Ok(Listed::Strange(held))
            }
            Err(failure) => self.still_there(&failure).map(|()| Listed::Refused),
        }
    }

    /// If it was the whole storage that refused, it is not of each thing.
    fn still_there(&self, failure: &io::Error) -> Result<(), StoreFailure> {
        if failure.kind() == ErrorKind::NotFound {
            return Err(StoreFailure::Unavailable);
        }
        self.files.is_there().map_err(unavailable)
    }
}

pub(crate) enum Listed {
    Names(Vec<String>),
    /// It is no folder.
    Strange(Held),
    Refused,
}

/// The streams of which there is something, each one once, without the feeds: a backup never has them (STO-1.12).
///
/// # Errors
///
/// The folder of a kind is not read: nobody would know what is left out.
pub(crate) fn streams(files: &Files) -> Result<BTreeSet<StreamName>, StoreFailure> {
    let mut streams = BTreeSet::new();
    for kind in StreamKind::ALL
        .iter()
        .filter(|kind| **kind != StreamKind::Feed)
    {
        for what in [STREAMS, BLOBS] {
            streams.extend(crate::reading::streams(files, what, *kind)?);
        }
    }
    Ok(streams)
}

/// What was read, once it is known whether it is what it has to be.
pub(crate) fn judged(held: Held, is_whole: impl FnOnce(&[u8]) -> bool) -> Held {
    match held {
        Held::Whole(content) if !is_whole(&content) => Held::Damaged(content),
        held => held,
    }
}
