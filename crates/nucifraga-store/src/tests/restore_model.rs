//! The model of `models/restore_cut.py`, step by step, and what the program shows compared with it (TST-2, ARC-2.7).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::invented::{names_on, paths_on};
use super::state::state_on;
use crate::Disk;

/// Of which state an entry of the first level is, by its number.
pub(super) type Entries = BTreeMap<String, usize>;

/// What there is in the first level.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct Shown {
    pub(super) top: Entries,
    pub(super) restoring: Coming,
    /// What was kept, and whether it is coming back.
    pub(super) replaced: Option<(Entries, bool)>,
}

/// What there is in `restoring`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) enum Coming {
    #[default]
    Nothing,
    /// It has no `complete`, and what it has says nothing.
    Unfinished,
    /// It has these entries, of those of its index.
    Complete(Entries),
}

/// The model. Each step adds what there is after it.
pub(super) struct Model {
    now: Shown,
    /// Those that come in, and what is done with those of before.
    index: BTreeSet<String>,
    is_first: bool,
    pub(super) trace: Vec<Shown>,
}

impl Model {
    pub(super) fn of(top: &Entries) -> Self {
        let now = Shown {
            top: top.clone(),
            ..Shown::default()
        };
        Self {
            trace: vec![now.clone()],
            now,
            index: BTreeSet::new(),
            is_first: false,
        }
    }

    fn step(&mut self) {
        self.trace.push(self.now.clone());
    }

    /// `restore`.
    pub(super) fn restore(&mut self, backup: &Entries) {
        self.now.restoring = Coming::Unfinished;
        self.step();
        self.index = backup.keys().cloned().collect();
        self.is_first = self.now.replaced.is_none();
        self.now.restoring = Coming::Complete(backup.clone());
        self.step();
        self.steps();
    }

    /// `undo`.
    pub(super) fn undo(&mut self) {
        let Some((kept, _)) = self.now.replaced.take() else {
            return;
        };
        self.now.replaced = Some((kept.clone(), true));
        self.step();
        self.index = kept.keys().cloned().collect();
        self.is_first = false;
        self.now.replaced = None;
        self.now.restoring = Coming::Complete(kept);
        self.step();
        self.steps();
    }

    fn steps(&mut self) {
        // (1)
        while let Some((name, state)) = self.now.top.pop_first() {
            if self.is_first {
                let (kept, _) = self.now.replaced.get_or_insert_default();
                kept.insert(name, state);
            }
            self.step();
        }
        // (2)
        for name in self.index.clone() {
            let Coming::Complete(coming) = &mut self.now.restoring else {
                panic!("it is complete")
            };
            let state = coming.remove(&name).unwrap();
            self.now.top.insert(name, state);
            self.step();
        }
        // (3)
        self.now.restoring = Coming::Unfinished;
        self.step();
        self.now.restoring = Coming::Nothing;
        self.step();
    }
}

/// The files of a whole state, by their paths.
pub(super) type State = BTreeMap<String, Vec<u8>>;

/// Of which state is each entry of a folder. Nothing, if one is being deleted. `format` is the same in all of them, so it is
/// of the one of `installation`.
pub(super) fn entries(disk: &dyn Disk, folder: &Path, states: &[State]) -> Option<Entries> {
    let there = state_on(disk, folder);
    let known = ["blobs", "format", "installation", "keys", "streams"];
    let names = names_on(disk, folder).into_iter();
    let names = names.filter(|name| known.contains(&name.as_str()));
    let entry = |state: &State, name: &str| -> State {
        let is_inside = |path: &&String| path.split('/').next() == Some(name);
        let paths = state.keys().filter(is_inside);
        paths
            .map(|path| (path.clone(), state[path].clone()))
            .collect()
    };
    let mut found = Entries::new();
    for name in names {
        let inside = entry(&there, &name);
        let of = states
            .iter()
            .position(|state| !inside.is_empty() && entry(state, &name) == inside)?;
        found.insert(name, of);
    }
    Some(found)
}

/// What a storage shows now. Nothing, while an entry is being deleted.
pub(super) fn shown(disk: &dyn Disk, storage: &Path, states: &[State]) -> Option<Shown> {
    let has = |path: &str| disk.look(&storage.join(path)).is_ok();
    let restoring = match (has("restoring"), has("restoring/complete")) {
        (false, _) => Coming::Nothing,
        (true, false) => Coming::Unfinished,
        (true, true) => Coming::Complete(entries(disk, &storage.join("restoring"), states)?),
    };
    let replaced = if has("replaced") {
        let kept = entries(disk, &storage.join("replaced"), states)?;
        Some((kept, has("replaced/complete")))
    } else {
        None
    };
    Some(Shown {
        top: entries(disk, storage, states)?,
        restoring,
        // It is made a moment before the first entry goes in.
        replaced: replaced.filter(|(kept, _)| !kept.is_empty()),
    })
}

/// Without `format`, whose state nobody can tell.
pub(super) fn without_format(mut shown: Shown) -> Shown {
    let forget = |entries: &mut Entries| {
        entries
            .entry("format".to_owned())
            .and_modify(|state| *state = 0);
    };
    forget(&mut shown.top);
    if let Coming::Complete(entries) = &mut shown.restoring {
        forget(entries);
    }
    if let Some((entries, _)) = &mut shown.replaced {
        forget(entries);
    }
    shown
}

/// Whether nothing half done is left in a storage.
pub(super) fn is_tidy(disk: &dyn Disk, storage: &Path) -> bool {
    let paths = paths_on(disk, storage);
    !paths
        .iter()
        .any(|path| path.contains(".tmp-") || path.starts_with("restoring"))
}
