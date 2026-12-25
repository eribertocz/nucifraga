//! The one way of looking at all that a folder keeps and of saying what is damaged in it (STO-4.12): in the storage, also
//! while somebody writes there, and in a backup. It writes nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, ErrorKind};

use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::types::stored_event_1::{StoredEvent, StoredEventBody};
use nucifraga_contracts::{Hash, Word};
use nucifraga_ports::{EventNumber, StoreFailure, StreamName};

use crate::batch::End;
use crate::begin::{self, essential};
use crate::cipher::InstallationKey;
use crate::closed::parts_of_blob;
use crate::files::{Files, STORAGE};
use crate::keys::{self, StoredKey, Wrapper};
use crate::layout::{
    self, BLOBS, FORMAT, INSTALLATION, KEYS_OF_NOBODY, KeyPath, STREAMS, Series, place_of_key,
};
use crate::reading::batch_of;
use crate::refusal::{is_strange, refused, unavailable};

/// One thing that was found, or that should be there.
pub(crate) struct Object {
    /// Where it is, inside the folder.
    pub(crate) path: String,
    /// Those with which it goes: if all of them are deleted, nothing is said of it. None, if it stays.
    pub(crate) of: Vec<StreamName>,
    pub(crate) weight: Weight,
    pub(crate) held: Held,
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

/// Looks at everything, and remembers which keys of the company are named and are not there.
pub(crate) struct Look<'a> {
    files: &'a Files,
    /// The installation key, if it has to open those of the first level.
    key: Option<&'a InstallationKey>,
    there: BTreeSet<KeyPath>,
    missing: BTreeMap<KeyPath, BTreeSet<StreamName>>,
}

impl<'a> Look<'a> {
    pub(crate) fn new(files: &'a Files, key: Option<&'a InstallationKey>) -> Self {
        Self {
            files,
            key,
            there: BTreeSet::new(),
            missing: BTreeMap::new(),
        }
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
            see(Object {
                path: name.to_owned(),
                of: Vec::new(),
                weight: Weight::Everything,
                held: judged(self.read(STORAGE, name)?, is_whole),
            })?;
        }
        Ok(())
    }

    /// The batches of a stream. They are followed by their numbers, because a list of the folder could be read while somebody
    /// writes there. Where that ends, the folder says whether there are more.
    ///
    /// # Errors
    ///
    /// Those of `first_level`.
    pub(crate) fn stream<E: From<StoreFailure>>(
        &mut self,
        stream: &StreamName,
        see: &mut impl FnMut(Object) -> Result<(), E>,
    ) -> Result<(), E> {
        let folder = layout::stream(stream);
        let mut walk = Walk::new(stream);
        if self
            .files
            .has_folder(&folder)
            .is_err_and(|failure| is_strange(&failure))
        {
            match self.names(&folder)? {
                Listed::Strange(held) => return see(walk.object(folder, held)),
                Listed::Refused => return see(walk.object(folder, Held::Refused)),
                // Somebody has just put it right.
                Listed::Names(_) => {}
            }
        }
        loop {
            // Twice, because it may come to be there while the folder is looked at.
            if self.next(&mut walk, see)? {
                continue;
            }
            let listed = match self.names(&folder)? {
                Listed::Names(names) => names,
                Listed::Strange(held) => return see(walk.object(folder, held)),
                Listed::Refused => {
                    let path = walk.path(walk.expected());
                    return see(walk.object(path, Held::Refused));
                }
            };
            if self.next(&mut walk, see)? {
                continue;
            }
            let listed = listed
                .iter()
                .filter_map(|name| layout::number_of_batch(name));
            let unseen: Vec<EventNumber> =
                listed.filter(|from| !walk.seen.contains(from)).collect();
            if let Some(hole) = walk.next()
                && unseen.iter().any(|from| *from > hole)
            {
                see(walk.object(walk.path(hole), Held::Missing))?;
                walk.pass(hole, None);
                continue;
            }
            // Those that no other one leads to.
            let Some(from) = unseen.into_iter().find(|from| walk.next() != Some(*from)) else {
                return Ok(());
            };
            self.batch(&mut walk, from, see)?;
        }
    }

    /// The batch that follows, if it is known which one it is and it is there.
    fn next<E: From<StoreFailure>>(
        &mut self,
        walk: &mut Walk<'_>,
        see: &mut impl FnMut(Object) -> Result<(), E>,
    ) -> Result<bool, E> {
        match walk.next() {
            Some(from) => self.batch(walk, from, see),
            None => Ok(false),
        }
    }

    /// Whether there is something there.
    fn batch<E: From<StoreFailure>>(
        &mut self,
        walk: &mut Walk<'_>,
        from: EventNumber,
        see: &mut impl FnMut(Object) -> Result<(), E>,
    ) -> Result<bool, E> {
        let (stream, path) = (walk.stream, walk.path(from));
        let read = self.read(&layout::stream(stream), &layout::batch(from))?;
        let is_late = walk.is_late(from);
        let mut end = None;
        let held = match read {
            Held::Missing => {
                if walk.next() != Some(from) {
                    walk.seen.insert(from);
                }
                return Ok(false);
            }
            Held::Whole(object) => match batch_of(stream, from, &object, walk.end.as_ref()) {
                Some((events, new)) if !is_late => {
                    self.name_keys(stream, keys_of(&events))?;
                    end = Some(new);
                    Held::Whole(object)
                }
                // What comes after it is not to be blamed for not following it.
                _ => Held::Damaged(object),
            },
            held => held,
        };
        see(walk.object(path, held))?;
        walk.pass(from, end);
        Ok(true)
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
        let object = |path, held| Object {
            path,
            of: vec![stream.clone()],
            weight: Weight::Itself,
            held,
        };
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

    /// Every key that a backup has, and those of the company that should be there. It goes after the streams and the blobs,
    /// which name them.
    ///
    /// # Errors
    ///
    /// Those of `first_level`, or a folder of keys is not read: nobody would know what is left out.
    pub(crate) fn keys<E: From<StoreFailure>>(
        &self,
        see: &mut impl FnMut(Object) -> Result<(), E>,
    ) -> Result<(), E> {
        let names = self.files.names(KEYS_OF_NOBODY);
        let essential = essential(&names.map_err(refused(KEYS_OF_NOBODY))?);
        let essential = essential.map(|name| format!("{KEYS_OF_NOBODY}/{name}"));
        let mut found = BTreeSet::new();
        for owner in keys::owners(self.files)? {
            for path in keys::of_owner(self.files, &owner)? {
                if layout::is_never_copied(&path) {
                    continue;
                }
                let is_essential = essential.iter().any(|one| one == path.as_str());
                let weight = if is_essential {
                    Weight::Everything
                } else {
                    Weight::Itself
                };
                let held = self.read_key(&path, weight)?;
                // One that was there a moment ago was deleted.
                if held != Held::Missing {
                    let path = path.as_str().to_owned();
                    found.insert(path.clone());
                    see(Object {
                        path,
                        of: Vec::new(),
                        weight,
                        held,
                    })?;
                }
            }
        }
        for path in essential.into_iter().filter(|path| !found.contains(path)) {
            see(Object {
                path,
                of: Vec::new(),
                weight: Weight::Everything,
                held: Held::Missing,
            })?;
        }
        for (path, streams) in &self.missing {
            if !found.contains(path.as_str()) {
                see(Object {
                    path: path.as_str().to_owned(),
                    of: streams.iter().cloned().collect(),
                    weight: Weight::Itself,
                    held: Held::Missing,
                })?;
            }
        }
        Ok(())
    }

    fn read_key(&self, path: &KeyPath, weight: Weight) -> Result<Held, StoreFailure> {
        let (folder, name) = place_of_key(path);
        let held = self.read(folder, name)?;
        Ok(judged(held, |object| match keys::stored(object) {
            Some(StoredKey::Wrapped(wrapped)) if wrapped.by == Wrapper::Installation => {
                let opens = |key: &InstallationKey| wrapped.open(path, &key.0).is_some();
                self.key.is_none_or(opens)
            }
            Some(StoredKey::Wrapped(_)) => weight == Weight::Itself,
            Some(StoredKey::Destroyed) => weight == Weight::Itself,
            None => false,
        }))
    }

    /// Notes the keys of the company that are named and are not there. Nobody ever destroys one.
    fn name_keys(
        &mut self,
        stream: &StreamName,
        named: impl IntoIterator<Item = KeyPath>,
    ) -> Result<(), StoreFailure> {
        for key in named {
            let (folder, name) = place_of_key(&key);
            let is_of_company = folder == KEYS_OF_NOBODY && Series::Company.number(name).is_some();
            if !is_of_company || self.there.contains(&key) {
                continue;
            }
            if self.read(folder, name)? == Held::Missing {
                self.missing.entry(key).or_default().insert(stream.clone());
            } else {
                self.there.insert(key);
            }
        }
        Ok(())
    }

    /// What a file holds, still without looking at whether it is right.
    ///
    /// # Errors
    ///
    /// The storage is gone.
    fn read(&self, folder: &str, name: &str) -> Result<Held, StoreFailure> {
        match self.files.read(folder, name, usize::MAX) {
            Ok(Some(content)) => Ok(Held::Whole(content)),
            Ok(None) => Ok(Held::Missing),
            Err(failure) if is_strange(&failure) => Ok(Held::Strange),
            Err(failure) => self.still_there(&failure).map(|()| Held::Refused),
        }
    }

    fn names(&self, folder: &str) -> Result<Listed, StoreFailure> {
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

enum Listed {
    Names(Vec<String>),
    /// It is no folder.
    Strange(Held),
    Refused,
}

/// Where whoever follows a stream is.
struct Walk<'a> {
    stream: &'a StreamName,
    /// What the next batch has to follow. After one that is not there or that says nothing, nobody knows it.
    end: Option<End>,
    /// The greatest batch that was seen, or was missed.
    last: Option<EventNumber>,
    seen: BTreeSet<EventNumber>,
}

impl<'a> Walk<'a> {
    fn new(stream: &'a StreamName) -> Self {
        Self {
            stream,
            end: End::of_nothing(stream).ok(),
            last: None,
            seen: BTreeSet::new(),
        }
    }

    fn next(&self) -> Option<EventNumber> {
        self.end.as_ref()?.next().ok()
    }

    /// The number that a batch would have that nobody can see.
    fn expected(&self) -> Option<EventNumber> {
        let after_last = || EventNumber::new(self.last?.get().saturating_add(1)).ok();
        self.next().or_else(after_last)
    }

    fn path(&self, from: impl Into<Option<EventNumber>>) -> String {
        let folder = layout::stream(self.stream);
        match from.into() {
            Some(from) => format!("{folder}/{}", layout::batch(from)),
            None => folder,
        }
    }

    fn object(&self, path: String, held: Held) -> Object {
        Object {
            path,
            of: vec![self.stream.clone()],
            weight: Weight::Itself,
            held,
        }
    }

    /// Whether what goes before it says that it should not be there.
    fn is_late(&self, from: EventNumber) -> bool {
        self.last.is_some_and(|last| from < last) || self.next().is_some_and(|next| from < next)
    }

    /// One that is late changes nothing.
    fn pass(&mut self, from: EventNumber, end: Option<End>) {
        if !self.is_late(from) {
            self.last = Some(from);
            self.end = end;
        }
        self.seen.insert(from);
    }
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

fn judged(held: Held, is_whole: impl FnOnce(&[u8]) -> bool) -> Held {
    match held {
        Held::Whole(content) if !is_whole(&content) => Held::Damaged(content),
        held => held,
    }
}

fn keys_of(events: &[StoredEvent]) -> BTreeSet<KeyPath> {
    let keys = events.iter().filter_map(|event| match &event.body {
        StoredEventBody::Encrypted(body) => Some(body.key.clone()),
        StoredEventBody::Clear(_) => None,
    });
    keys.collect()
}
