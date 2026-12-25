//! What there is in a storage that Nucifraga did not make, which a backup does not copy and tells (STO-4.12).

use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::{Hash, Identifier, Word};
use nucifraga_ports::StoredPath;

use crate::files::{Files, STORAGE, UNFINISHED};
use crate::layout::{
    self, BLOBS, CHANGING, COPYING, FORMAT, GONE, INSTALLATION, KEYS, LOCK, MARKS, OF_THE_SYSTEM,
    REPLACED, RESERVE, RESTORING, SOCKET, STREAMS,
};
use crate::shown_path::shown_path;

/// What the first level may have.
const FIRST_LEVEL: [&str; 14] = [
    BLOBS,
    CHANGING,
    COPYING,
    FORMAT,
    INSTALLATION,
    KEYS,
    LOCK,
    MARKS,
    OF_THE_SYSTEM,
    REPLACED,
    RESERVE,
    RESTORING,
    SOCKET,
    STREAMS,
];

/// Each file or folder with a name that is not of the layout. What the disk refuses is told by whoever copies.
pub(crate) fn of_nobody(files: &Files) -> Vec<StoredPath> {
    let mut found = Found {
        files,
        paths: Vec::new(),
    };
    found.others(STORAGE, |name| FIRST_LEVEL.contains(&name));
    for what in [STREAMS, BLOBS] {
        let is_kind = |name: &str| StreamKind::ALL.iter().any(|kind| kind.word() == name);
        for kind in found.others(what, is_kind) {
            if kind == StreamKind::Feed.word() {
                continue;
            }
            let of_kind = format!("{what}/{kind}");
            for id in found.others(&of_kind, is_identifier) {
                let folder = format!("{of_kind}/{id}");
                found.others(&folder, |name| match what {
                    BLOBS => Hash::as_it_came(name.to_owned()).is_ok(),
                    _ => name == GONE || layout::number_of_batch(name).is_some(),
                });
            }
        }
    }
    for owner in found.others(KEYS, is_identifier) {
        let folder = format!("{KEYS}/{owner}");
        found.others(&folder, |name| layout::key(&folder, name).is_some());
    }
    found.paths
}

fn is_identifier(name: &str) -> bool {
    Identifier::as_it_came(name.to_owned()).is_ok()
}

struct Found<'a> {
    files: &'a Files,
    paths: Vec<StoredPath>,
}

impl Found<'_> {
    /// Notes what a folder has with a name that is not one of these, and gives those that are.
    fn others(&mut self, folder: &str, is_ours: impl Fn(&str) -> bool) -> Vec<String> {
        let mut names = self.files.names(folder).unwrap_or_default();
        names.retain(|name| !name.starts_with(UNFINISHED));
        let (ours, others): (Vec<_>, Vec<_>) = names.into_iter().partition(|name| is_ours(name));
        let others = others.into_iter().map(|name| match folder {
            STORAGE => name,
            folder => format!("{folder}/{name}"),
        });
        self.paths
            .extend(others.filter_map(|path| shown_path(&path)));
        ours
    }
}
