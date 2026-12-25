//! Which keys are damaged, do not open or should be there (STO-4.12).

use std::collections::BTreeSet;

use nucifraga_ports::{StoreFailure, StreamName};

use crate::begin::essential;
use crate::cipher::InstallationKey;
use crate::keys::{self, StoredKey, Wrapper};
use crate::layout::{self, KEYS_OF_NOBODY, KeyPath, Series, place_of_key};
use crate::objects::{Held, Look, Object, Weight, judged};
use crate::refusal::refused;

impl Look<'_> {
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
                let path_text = path.as_str().to_owned();
                let is_essential = essential.contains(&path_text);
                let weight = if is_essential {
                    Weight::Everything
                } else {
                    Weight::Itself
                };
                let held = self.read_key(&path, weight)?;
                // One that was there a moment ago was deleted.
                if held == Held::Missing {
                    continue;
                }
                found.insert(path_text.clone());
                see(if is_essential {
                    Object::essential(path_text, held)
                } else {
                    Object::of(Vec::new(), path_text, held)
                })?;
            }
        }
        for path in essential.into_iter().filter(|path| !found.contains(path)) {
            see(Object::essential(path, Held::Missing))?;
        }
        for (path, streams) in &self.missing {
            if !found.contains(path.as_str()) {
                let streams = streams.iter().cloned().collect();
                see(Object::of(streams, path.as_str().to_owned(), Held::Missing))?;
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
            // It serves, but not for what everything needs.
            Some(StoredKey::Wrapped(_) | StoredKey::Destroyed) => weight == Weight::Itself,
            None => false,
        }))
    }

    /// Notes the keys of the company that are named and are not there. Nobody ever destroys one.
    pub(crate) fn name_keys(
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
            // If the disk does not say it now, the list of the keys says it at the end.
            if matches!(self.read(folder, name)?, Held::Missing | Held::Refused) {
                self.missing.entry(key).or_default().insert(stream.clone());
            } else {
                self.there.insert(key);
            }
        }
        Ok(())
    }
}
