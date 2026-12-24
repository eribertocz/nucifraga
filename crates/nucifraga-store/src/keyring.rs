//! The keys of the storage: which one is in use, how one is made and how it is destroyed (STO-3, FMT-5.8). Whoever calls has
//! the lock, so a key is not destroyed between looking at it and using it.

use std::collections::BTreeSet;

use nucifraga_ports::{Owner, PersonalKey, StoreFailure};

use crate::Directory;
use crate::cipher::Key;
use crate::deletion::remove;
use crate::directory::State;
use crate::files::UNFINISHED;
use crate::keys::{self, DataKey, StoredKey, Wrapped, Wrapper, is_old};
use crate::layout::{self, KEYS_OF_NOBODY, KeyPath, Series, damaged, place_of_key};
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
    /// It is still to be made, because there is none or the last one is old.
    ToMake(KeyPath),
}

impl Directory {
    /// The key of what is read. Nothing, if it was destroyed: that of a person that is not there was too (FMT-5.8).
    ///
    /// # Errors
    ///
    /// It is damaged, or the disk refuses it.
    pub(crate) fn key_to_open(
        &self,
        state: &mut State,
        path: &KeyPath,
    ) -> Result<Option<DataKey>, StoreFailure> {
        match self.find_key(state, path)? {
            Found::Open(key) => Ok(Some(key)),
            Found::Nothing if place_of_key(path).0 == KEYS_OF_NOBODY => Err(damaged(path.as_str())),
            Found::Destroyed | Found::Nothing => Ok(None),
        }
    }

    /// The key in use of an owner. Nothing, if it was destroyed and what it closed is over.
    ///
    /// # Errors
    ///
    /// Those of `key_to_open`.
    pub(crate) fn key_in_use(
        &self,
        state: &mut State,
        owner: &Owner,
    ) -> Result<Option<InUse>, StoreFailure> {
        let key = match owner {
            Owner::Nobody => return Ok(Some(InUse::None)),
            Owner::Company => self.last_key(state, KEYS_OF_NOBODY, Series::Company)?,
            Owner::Person(PersonalKey {
                person,
                thing: None,
            }) => self.last_key(state, &layout::keys(person), Series::Person)?,
            Owner::Person(PersonalKey {
                person,
                thing: Some(thing),
            }) => {
                let path = path_of(&layout::keys(person), thing.as_str())?;
                match self.find_key(state, &path)? {
                    Found::Open(key) => InUse::Open(key),
                    Found::Nothing => InUse::ToMake(path),
                    Found::Destroyed => return Ok(None),
                }
            }
        };
        Ok(Some(key))
    }

    /// Makes the key in use, if it is still to be made. It is on disk before anything that it closes.
    ///
    /// # Errors
    ///
    /// The storage cannot be written.
    pub(crate) fn key_to_write(
        &self,
        state: &mut State,
        owner: &Owner,
        in_use: InUse,
        need: Need,
    ) -> Result<Option<DataKey>, StoreFailure> {
        let path = match in_use {
            InUse::None => return Ok(None),
            InUse::Open(key) => return Ok(Some(key)),
            InUse::ToMake(path) => path,
        };
        let above = match owner {
            // It is wrapped by that of its person, which may have to be made too.
            Owner::Person(PersonalKey {
                person,
                thing: Some(_),
            }) => {
                let last = self.last_key(state, &layout::keys(person), Series::Person)?;
                let person = Owner::Person(PersonalKey {
                    person: person.clone(),
                    thing: None,
                });
                self.key_to_write(state, &person, last, need)?
            }
            _ => None,
        };
        self.make_key(state, path, above.as_ref(), need).map(Some)
    }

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
            self.files.place(folder, name, &object)
        })?;
        state.keys.remember(folder);
        // What closes is what is on disk: if there was already another one, that one is used (STO-1.2).
        match self.find_key(state, &key.path)? {
            Found::Open(key) => Ok(key),
            Found::Destroyed | Found::Nothing => Err(StoreFailure::Unavailable),
        }
    }

    /// The last key of a series. An old one, or one that was destroyed, is followed by another.
    fn last_key(
        &self,
        state: &mut State,
        folder: &str,
        series: Series,
    ) -> Result<InUse, StoreFailure> {
        let names = self.files.names(folder).map_err(refused(folder))?;
        let Some(last) = series.last(&names) else {
            let first = path_of(folder, &series.name(1))?;
            // The company has one from the beginning, and nobody ever takes it away.
            return match series {
                Series::Company => Err(damaged(first.as_str())),
                Series::Person => Ok(InUse::ToMake(first)),
            };
        };
        let path = path_of(folder, &series.name(last))?;
        let next = path_of(folder, &series.name(last.saturating_add(1)))?;
        Ok(match self.stored_key(state, &path)? {
            Some(StoredKey::Wrapped(wrapped)) if !is_old(&wrapped.born, &self.clock.now()) => {
                InUse::Open(self.open_first_level(&path, &wrapped)?)
            }
            _ => InUse::ToMake(next),
        })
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
        let Some(StoredKey::Wrapped(stored)) = self.stored_key(state, above)? else {
            return Ok(Found::Destroyed);
        };
        let above = self.open_first_level(above, &stored)?;
        let key = wrapped.open(path, &above.key);
        key.map(Found::Open).ok_or_else(|| damaged(path.as_str()))
    }

    /// One that the installation key wraps. The start has seen that this key is the right one, so if it does not open, it is
    /// not of this place.
    fn open_first_level(&self, path: &KeyPath, wrapped: &Wrapped) -> Result<DataKey, StoreFailure> {
        let key = match wrapped.by {
            Wrapper::Installation => wrapped.open(path, &self.key.0),
            Wrapper::Key(_) => None,
        };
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
        if !self.files.has_folder(folder).map_err(refused(folder))? {
            return Ok(None);
        }
        if !state.keys.on_disk.contains(folder) {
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
        let folder = layout::keys(&key.person);
        let mut names = match &key.thing {
            Some(thing) => vec![thing.as_str().to_owned()],
            None => self.files.names(&folder).map_err(refused(&folder))?,
        };
        names.sort_by_key(|name| Series::Person.number(name).is_none());
        let mut destroyed = Ok(());
        for path in names.iter().filter_map(|name| layout::key(&folder, name)) {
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
        let settled = if self.files.has_folder(folder).map_err(at(folder))? {
            self.files.settle(folder)
        } else {
            self.files.settle_missing(folder)
        };
        settled.map_err(at(folder))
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
