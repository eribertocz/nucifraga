//! The folders and the keys that a configuration names, and whether one is inside another (STO-4.14).

use std::path::{Path, PathBuf};

use toml::Value as Written;

use super::document::Document;
use super::faults;
use super::names::{OUTSIDE_COPY, PREVIOUS_SIGNING_KEY, SIGNING_KEY, STORAGE_KEY, STORAGE_PATH};
use crate::answer::Faults;
use crate::inside::are_together;
use crate::named::find;

/// Something that the configuration says where it is.
pub(super) struct Place {
    /// Its key in the configuration.
    name: String,
    /// That of its path, which may be inside it.
    at: String,
    pub(super) path: PathBuf,
    kind: Kind,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kind {
    Folder,
    Key,
}

impl Place {
    pub(super) fn is_key(&self) -> bool {
        self.kind == Kind::Key
    }
}

/// Those that have a complete path. One without it already has its error.
pub(super) fn named(document: &Document) -> Vec<Place> {
    let folders = [STORAGE_PATH.to_owned(), format!("{OUTSIDE_COPY}.path")];
    let folders = folders.map(|name| (name.clone(), name, Kind::Folder));
    let keys = [STORAGE_KEY, SIGNING_KEY, PREVIOUS_SIGNING_KEY];
    let keys = keys.map(|name| (name.to_owned(), format!("{name}.file"), Kind::Key));
    let places = folders.into_iter().chain(keys);
    let places = places.filter_map(|(name, at, kind)| {
        let path = Path::new(find(&document.table, &at).and_then(Written::as_str)?);
        path.is_absolute().then(|| Place {
            name,
            at,
            path: path.to_owned(),
            kind,
        })
    });
    places.collect()
}

/// Two keys may be in the same folder, or be the same file.
pub(super) fn check(document: &Document, found: &mut Faults) {
    let places = named(document);
    for (number, place) in places.iter().enumerate() {
        let folders = places.iter().take(number).filter(|other| !other.is_key());
        for folder in folders.filter(|folder| are_together(&place.path, &folder.path)) {
            found.push(faults::together(
                document.position(&place.at),
                &place.name,
                &folder.name,
                "inside",
            ));
        }
    }
}
