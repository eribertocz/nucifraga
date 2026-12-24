//! The keys of the storage: which one is in use, how one is made and how it is destroyed (STO-3, FMT-5.8). Whoever calls has
//! the lock, so a key is not destroyed between looking at it and using it.

use std::collections::BTreeSet;
use std::io::ErrorKind;

use nucifraga_ports::{Content, Owner, PersonalKey, StoreFailure, StreamName};

use crate::Directory;
use crate::cipher::Key;
use crate::deletion::remove;
use crate::directory::State;
use crate::files::{Placed, UNFINISHED};
use crate::keys::{self, DataKey, StoredKey, Wrapped, Wrapper, is_of_now};
use crate::layout::{self, KEYS_OF_NOBODY, KeyPath, Series, damaged, place_of_key};
use crate::reading;
use crate::refusal::{Refused, at, refused};
use crate::room::Need;
use crate::streams::REMEMBERED;

/// What is remembered of the keys. None of them stays open.
#[derive(Default)]
pub(crate) struct Keys {
    /// The folders whose names that are seen are on disk.
    on_disk: BTreeSet<String>,
    /// Those that were read and are wrong. They are never forgotten: nobody uses one again.
    damaged: BTreeSet<KeyPath>,
}

impl Keys {
    fn remember(&mut self, folder: &str) {
        if self.on_disk.len() >= REMEMBERED {
            self.on_disk.clear();
        }
        self.on_disk.insert(folder.to_owned());
    }
}

/// What there is with the path of a key.
enum Found {
    Open(DataKey),
    Destroyed,
    Nothing,
}

/// The key with which something of an owner is written, before writing it.
pub(crate) enum InUse {
    /// None: it is written in clear.
    None,
    Open(DataKey),
    /// That of a thing, which is still to be made.
    ToMake(KeyPath),
    /// There is none in this folder, or the last one is not to be used any more.
    ToFollow(String, Series),
}

impl Directory {
    /// The key of what is read.
    ///
    /// # Errors
    ///
    /// The disk refuses it.
    pub(crate) fn key_to_open(
        &self,
        state: &mut State,
        path: &KeyPath,
    ) -> Result<Content<DataKey>, StoreFailure> {
        let found = self.find_key(state, path);
        let found = found.and_then(|found| match found {
            Found::Open(key) => Ok(Content::Readable(key)),
            Found::Destroyed => Ok(Content::Destroyed),
            Found::Nothing => was_destroyed(path).map(|()| Content::Destroyed),
        });
        match found {
            Err(StoreFailure::Damaged(path)) => Ok(Content::Damaged(path)),
            found => found,
        }
    }

    /// The key in use of an owner. Nothing, if it was destroyed and what it closed is over.
    ///
    /// # Errors
    ///
    /// It is damaged, or the disk refuses it.
    pub(crate) fn key_in_use(
        &self,
        state: &mut State,
        owner: &Owner,
    ) -> Result<Option<InUse>, StoreFailure> {
        let key = match owner {
            Owner::Nobody => return Ok(Some(InUse::None)),
            Owner::Company => {
                return self
                    .last_key(state, KEYS_OF_NOBODY, Series::Company)
                    .map(Some);
            }
            Owner::Person(key) => key,
        };
        let folder = layout::keys(key.person());
        let Some(thing) = key.thing() else {
            return self.last_key(state, &folder, Series::Person).map(Some);
        };
        let path = path_of(&folder, thing.as_str())?;
        Ok(match self.find_key(state, &path)? {
            Found::Open(key) => Some(InUse::Open(key)),
            Found::Nothing => Some(InUse::ToMake(path)),
            Found::Destroyed => None,
        })
    }

    /// Makes the key in use, if it is still to be made, to write in this stream. It is on disk before anything that it
    /// closes.
    ///
    /// # Errors
    ///
    /// The storage cannot be written.
    pub(crate) fn key_to_write(
        &self,
        state: &mut State,
        stream: &StreamName,
        in_use: InUse,
        need: Need,
    ) -> Result<Option<DataKey>, StoreFailure> {
        let (path, above) = match in_use {
            InUse::None => return Ok(None),
            InUse::Open(key) => return Ok(Some(key)),
            InUse::ToMake(path) => {
                // It is wrapped by that of its person, which may have to be made too.
                let person = self.last_key(state, place_of_key(&path).0, Series::Person)?;
                let above = self.key_to_write(state, stream, person, need)?;
                (path, above)
            }
            InUse::ToFollow(folder, series) => {
                (self.next_path(state, stream, &folder, series)?, None)
            }
        };
        self.make_key(state, path, above.as_ref(), need).map(Some)
    }

    /// Whoever calls has seen, with the lock, that there is none with this path.
    fn make_key(
        &self,
        state: &mut State,
        path: KeyPath,
        above: Option<&DataKey>,
        need: Need,
    ) -> Result<DataKey, StoreFailure> {
        let by = above.map_or((Wrapper::Installation, &self.key.0), |above| {
            (Wrapper::Key(above.path.clone()), &above.key)
        });
        let randomness = &*self.files.randomness;
        let key = Key::new(randomness).map_err(|_| StoreFailure::Unavailable)?;
        let key = DataKey { path, key };
        let object = Wrapped::new(randomness, &key, by, self.clock.now())?.object();
        let (folder, name) = place_of_key(&key.path);
        state.keys.on_disk.remove(folder);
        self.write(state, need, key.path.as_str(), || {
            self.files.settle(folder)?;
            match self.files.place(folder, name, &object)? {
                Placed::New => Ok(()),
                // What this one closed would never be read.
                Placed::Taken => Err(ErrorKind::AlreadyExists.into()),
            }
        })?;
        state.keys.remember(folder);
        Ok(key)
    }

    /// The last key of a series, if it is to be used. One that was destroyed is not, nor one that is old.
    fn last_key(
        &self,
        state: &mut State,
        folder: &str,
        series: Series,
    ) -> Result<InUse, StoreFailure> {
        let names = self.files.names(folder).map_err(refused(folder))?;
        let Some(last) = series.last(&names) else {
            // The company has one from the beginning, and nobody ever takes it away.
            if series == Series::Company {
                return Err(damaged(path_of(folder, &series.name(1))?.as_str()));
            }
            return Ok(InUse::ToFollow(folder.to_owned(), series));
        };
        let path = path_of(folder, &series.name(last))?;
        Ok(match self.stored_key(state, &path)? {
            Some(StoredKey::Wrapped(wrapped)) if is_of_now(&wrapped.born, &self.clock.now()) => {
                InUse::Open(self.open_first_level(&path, &wrapped)?)
            }
            _ => InUse::ToFollow(folder.to_owned(), series),
        })
    }

    /// The path of a new key of a series. The number of one that was lost is not given again: whoever puts its file back
    /// loses nothing (FMT-5.8).
    fn next_path(
        &self,
        state: &mut State,
        stream: &StreamName,
        folder: &str,
        series: Series,
    ) -> Result<KeyPath, StoreFailure> {
        let (mut names, refused) = self.known_names(folder)?;
        refused.map_or(Ok(()), Err)?;
        let last = reading::keys_of_last_batch(&self.files, stream);
        let last = last.map_err(|unread| state.streams.unread(stream, unread))?;
        names.extend(names_in(folder, &last));
        let last = series.last(&names).unwrap_or_default();
        path_of(folder, &series.name(last.saturating_add(1)))
    }

    /// The names of the keys of a folder, also of those that are not there and that another one names as the one that wraps
    /// it; and the first one that the disk refuses to read, if there is one.
    fn known_names(
        &self,
        folder: &str,
    ) -> Result<(Vec<String>, Option<StoreFailure>), StoreFailure> {
        let mut names = self.files.names(folder).map_err(refused(folder))?;
        let (mut wrappers, mut told) = (Vec::new(), None);
        for path in names.iter().filter_map(|name| layout::key(folder, name)) {
            match keys::read(&self.files, &path) {
                Ok(Some(StoredKey::Wrapped(Wrapped {
                    by: Wrapper::Key(above),
                    ..
                }))) => wrappers.push(above),
                Ok(_) | Err(StoreFailure::Damaged(_)) => {}
                Err(refused) => told = told.or(Some(refused)),
            }
        }
        names.extend(names_in(folder, &wrappers));
        Ok((names, told))
    }

    fn find_key(&self, state: &mut State, path: &KeyPath) -> Result<Found, StoreFailure> {
        let wrapped = match self.stored_key(state, path)? {
            None => return Ok(Found::Nothing),
            Some(StoredKey::Destroyed) => return Ok(Found::Destroyed),
            Some(StoredKey::Wrapped(wrapped)) => wrapped,
        };
        let Wrapper::Key(above) = &wrapped.by else {
            return self.open_first_level(path, &wrapped).map(Found::Open);
        };
        // Nobody opens it without the one above.
        let stored = match self.stored_key(state, above)? {
            None => return was_destroyed(above).map(|()| Found::Destroyed),
            Some(StoredKey::Destroyed) => return Ok(Found::Destroyed),
            Some(StoredKey::Wrapped(stored)) => stored,
        };
        let above = self.open_first_level(above, &stored)?;
        let key = wrapped.open(path, &above.key);
        key.map(Found::Open).ok_or_else(|| damaged(path.as_str()))
    }

    /// One that the installation key has to wrap. The start has seen that this key is the right one, so if it does not open,
    /// it is not of this place, or another one wraps it.
    fn open_first_level(&self, path: &KeyPath, wrapped: &Wrapped) -> Result<DataKey, StoreFailure> {
        let key = wrapped.open(path, &self.key.0);
        key.ok_or_else(|| damaged(path.as_str()))
    }

    /// The file of a key. It is on disk: whoever is told that a key is there writes with it, and whoever is told that it was
    /// destroyed believes it.
    fn stored_key(
        &self,
        state: &mut State,
        path: &KeyPath,
    ) -> Result<Option<StoredKey>, StoreFailure> {
        if state.keys.damaged.contains(path) {
            return Err(damaged(path.as_str()));
        }
        let (folder, _) = place_of_key(path);
        if !state.keys.on_disk.contains(folder) {
            if !self.files.has_folder(folder).map_err(refused(folder))? {
                return Ok(None);
            }
            self.files.settle(folder).map_err(refused(folder))?;
            state.keys.remember(folder);
        }
        let read = keys::read(&self.files, path);
        if let Err(StoreFailure::Damaged(_)) = read {
            state.keys.damaged.insert(path.clone());
        }
        read
    }

    /// Destroys the key of a thing, or all those of a person: first those that wrap the others. What the disk refuses is told
    /// after destroying the rest.
    ///
    /// # Errors
    ///
    /// The storage cannot be written.
    pub(crate) fn destroy_keys(
        &self,
        state: &mut State,
        key: &PersonalKey,
    ) -> Result<(), StoreFailure> {
        let folder = layout::keys(key.person());
        let (names, refused) = match key.thing() {
            Some(thing) => (vec![thing.as_str().to_owned()], None),
            None => self.known_names(&folder)?,
        };
        // Each one that is missing was lost, and its place is taken too: whoever puts it back opens nothing.
        let last = match key.thing() {
            Some(_) => 0,
            None => Series::Person.last(&names).unwrap_or(1),
        };
        let persons = (1..=last).map(|number| Series::Person.name(number));
        let things = names.into_iter();
        let things = things.filter(|name| Series::Person.number(name).is_none());
        let mut destroyed = refused.map_or(Ok(()), Err);
        for path in persons
            .chain(things)
            .filter_map(|name| layout::key(&folder, &name))
        {
            destroyed = destroyed.and(self.destroy_one(state, &path));
        }
        let now = self.clock.now();
        let tidy = || self.tidy_keys(&folder);
        let tidied = state.reserve.write(&self.files, &now, Need::Upkeep, tidy);
        destroyed.and(tidied.map_err(|refused| refused.told()))
    }

    /// Takes away what a call that failed left there, which may be another name of a key.
    fn tidy_keys(&self, folder: &str) -> Result<(), Refused> {
        remove(&self.files, folder, |name| name.starts_with(UNFINISHED))?;
        if self.files.has_folder(folder).map_err(at(folder))? {
            self.files.settle(folder).map_err(at(folder))?;
        }
        Ok(())
    }

    /// If it cannot be read it is replaced all the same: that is how it is solved.
    fn destroy_one(&self, state: &mut State, path: &KeyPath) -> Result<(), StoreFailure> {
        if let Ok(Some(StoredKey::Destroyed)) = self.stored_key(state, path) {
            return Ok(());
        }
        let (folder, name) = place_of_key(path);
        state.keys.on_disk.remove(folder);
        let object = keys::destroyed(&self.clock.now());
        self.write(state, Need::Upkeep, path.as_str(), || {
            self.files.has_folder(folder)?;
            self.files.settle(folder)?;
            self.files.replace(folder, name, &object)
        })?;
        state.keys.damaged.remove(path);
        state.keys.remember(folder);
        Ok(())
    }
}

/// No owner and no name make a path that is not of a key.
fn path_of(folder: &str, name: &str) -> Result<KeyPath, StoreFailure> {
    layout::key(folder, name).ok_or(StoreFailure::Unavailable)
}

/// The names of those of these keys that are of a folder.
fn names_in(folder: &str, keys: &[KeyPath]) -> Vec<String> {
    let places = keys.iter().map(place_of_key);
    let inside = places.filter(|(one, _)| *one == folder);
    inside.map(|(_, name)| name.to_owned()).collect()
}

/// That a key that is not there was destroyed: only that of a thing is ever taken away.
///
/// # Errors
///
/// It is one that stays, so it is missing (FMT-5.8).
fn was_destroyed(path: &KeyPath) -> Result<(), StoreFailure> {
    let (folder, name) = place_of_key(path);
    if folder == KEYS_OF_NOBODY || Series::Person.number(name).is_some() {
        Err(damaged(path.as_str()))
    } else {
        Ok(())
    }
}
