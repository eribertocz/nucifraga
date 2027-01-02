//! The outside place: one file for each seal (the fifth part of FMT-4.11).

mod copy;
mod ends;
mod lists;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::rc::Rc;

use crate::disk::{self, Found, Refused};
use crate::fault::{Fault, Form, Note, Said, date};
use crate::hash::Hash;
use crate::installation::{self, Stop};
use crate::record::{Order, Seal};
use crate::schema::Schemas;
use crate::seals::{Seals, key_of};
use crate::storage::Sealed;
use crate::words::file_name;
use copy::{Copy, List};
use ends::Ends;
use lists::Lists;

/// The path with which the file `installation` of the outside place is said.
const INSTALLATION: &str = "outside/installation";

/// What the outside place has, read before the storage.
#[derive(Default)]
pub(crate) struct Outside {
    /// Nothing, if the place is empty.
    pub(crate) installation: Option<String>,
    files: Vec<File>,
}

/// A file with the name of one of a seal.
struct File {
    number: u64,
    replica: String,
    path: String,
    /// Nothing, if it cannot be read or does not have its form.
    copy: Option<Copy>,
}

impl Outside {
    /// It fails if its `installation` is damaged, or is not there and there are files of seals.
    pub(crate) fn read(folder: &Path, schemas: &Schemas) -> Result<Self, Stop> {
        let installation = match installation::read(folder).map_err(of_place)? {
            Found::Whole(installation) => Some(installation),
            Found::Nothing => None,
            Found::Unreadable => return Err(Stop::Damaged(INSTALLATION)),
        };
        let names = disk::names(folder, Path::new("")).map_err(of_place)?;
        let Found::Whole(names) = names else {
            return Err(Stop::Damaged(INSTALLATION));
        };
        let mut files = Vec::new();
        for name in names {
            let said = file_name(&name);
            let Some((number, replica)) = of_seal(&said) else {
                continue;
            };
            let found = disk::file(folder, Path::new(&name)).map_err(of_place)?;
            files.push(File {
                number,
                replica: replica.to_owned(),
                path: format!("outside/{said}"),
                copy: match found.and_then(|bytes| Copy::read(&bytes, schemas)) {
                    Found::Whole(copy) => Some(copy),
                    Found::Nothing | Found::Unreadable => None,
                },
            });
        }
        if installation.is_none() && !files.is_empty() {
            return Err(Stop::Damaged(INSTALLATION));
        }
        files.sort_by(|one, other| (one.number, &one.replica).cmp(&(other.number, &other.replica)));
        Ok(Self {
            installation,
            files,
        })
    }

    /// It fails if the two folders are of two installations.
    pub(crate) fn check_installation(&self, of_storage: &str) -> Result<(), Stop> {
        match &self.installation {
            Some(installation) if installation != of_storage => Err(Stop::Another(INSTALLATION)),
            _ => Ok(()),
        }
    }

    /// The files that can be read, in order.
    fn copies(&self) -> impl Iterator<Item = (&File, &Copy)> {
        let files = self.files.iter();
        files.filter_map(|file| file.copy.as_ref().map(|copy| (file, copy)))
    }

    pub(crate) fn seals(&self) -> impl Iterator<Item = &Rc<Seal>> {
        self.copies().map(|(_, copy)| &copy.seal)
    }
}

/// Its path is said as those of the faults.
fn of_place(Refused(path): Refused) -> Stop {
    Stop::Refused(format!("outside/{path}"))
}

/// `<number>-<replica>.json`, with the number in 12 digits (FMT-4.5).
fn of_seal(name: &str) -> Option<(u64, &str)> {
    let (number, replica) = name.strip_suffix(".json")?.split_once('-')?;
    let number = Some(number).filter(|number| crate::schema::is_number(number, 12))?;
    Some((number.parse().ok()?, replica))
}

/// What is found in the outside place, with what is told.
pub(crate) struct Looked {
    pub(crate) faults: Vec<Fault>,
    pub(crate) notes: Vec<Note>,
    /// The seal that is the last one: that of the storage or, without it, the end that was taken.
    pub(crate) last: Option<Rc<Seal>>,
    /// How many records the last seal names, as far as it is known. Only without the storage.
    pub(crate) records: u64,
}

/// What the files are looked at with.
struct Judge<'a> {
    seals: &'a Seals,
    /// The hash of the event of each seal of the storage whose signature is right there. Nothing, without the storage.
    stored: Option<BTreeMap<Hash, Hash>>,
    installation: &'a str,
    there: BTreeSet<Hash>,
    lists: Lists,
    /// Those that the last seal does not reach because a restore could not see them.
    unjoined: BTreeSet<Hash>,
}

/// The fifth part. `stored` has the seals of the storage, if it is looked at.
pub(crate) fn check(
    outside: &Outside,
    seals: &Seals,
    stored: Option<&[&Sealed]>,
    installation: &str,
) -> Looked {
    let there: BTreeSet<Hash> = outside.seals().map(|seal| seal.hash).collect();
    let ends = match stored {
        Some(stored) => Ends::of_storage(seals, &there, stored),
        None => Ends::of_outside(seals, &there, outside),
    };
    let judge = Judge {
        seals,
        stored: stored.map(|stored| {
            let stored = stored.iter().filter(|one| seals.believes(&one.seal));
            stored.map(|one| (one.seal.hash, one.event)).collect()
        }),
        installation,
        there,
        lists: Lists::read(outside),
        unjoined: ends.unjoined,
    };
    let greatest = outside.seals().map(|seal| seal.number).max();
    let mut faults = Vec::new();
    let cut = outside
        .copies()
        .find(|(_, copy)| ends.cut.contains(&copy.seal.hash));
    if let Some((file, _)) = cut {
        let form = Form::Cut {
            number: ends.last.as_ref().map_or(0, |last| last.number),
            outside: greatest.unwrap_or_default(),
        };
        faults.push(Fault::new(&file.path, form));
    }
    let mut broken: BTreeSet<&str> = BTreeSet::new();
    for file in &outside.files {
        if let Some(fault) = judge.fault(file)
            && broken.insert(&file.replica)
        {
            faults.push(fault);
        }
    }
    let records = ends.last.as_ref().filter(|_| stored.is_none());
    Looked {
        faults,
        notes: judge.notes(outside, ends.last.as_deref()),
        records: records.map_or(0, |last| judge.lists.records(last)),
        last: ends.last,
    }
}

impl Judge<'_> {
    /// The first thing broken of a file.
    fn fault(&self, file: &File) -> Option<Fault> {
        let altered = || Some(Fault::altered(&file.path));
        let Some(copy) = &file.copy else {
            return altered();
        };
        let seal = &copy.seal;
        if (seal.number, &copy.replica) != (file.number, &file.replica) {
            return altered();
        }
        if self.is_unjoined(seal) {
            return None;
        }
        let of_seal = match &self.stored {
            None => self.seals.fault_of(seal, self.installation, &file.path),
            Some(_) if !self.seals.believes(seal) => Some(key_of(seal, &file.path)),
            Some(_) => None,
        };
        if of_seal.is_some() {
            return of_seal;
        }
        let stored = self
            .stored
            .as_ref()
            .and_then(|stored| stored.get(&seal.hash));
        let another = stored.is_some_and(|event| *event != copy.event);
        let is_there = |hash: Option<Hash>| hash.is_some_and(|hash| self.there.contains(&hash));
        let names_nothing = seal.outside().is_some_and(|end| !is_there(Some(end.hash)));
        let joins_nothing = seal.has_order(Order::Joined) && !is_there(seal.before);
        if another
            || names_nothing
            || joins_nothing
            || copy.brings_more()
            || self.lists.accuses(&file.path)
        {
            return altered();
        }
        None
    }

    /// It is not joined yet: it is told, and it is believed when it is joined.
    fn is_unjoined(&self, seal: &Seal) -> bool {
        self.unjoined.contains(&seal.hash) && !self.seals.knows(seal.hash)
    }

    fn notes(&self, outside: &Outside, last: Option<&Seal>) -> Vec<Note> {
        let mut notes = Vec::new();
        for seal in outside.seals().filter(|seal| self.seals.believes(seal)) {
            if seal
                .before
                .is_some_and(|before| !self.there.contains(&before))
            {
                let values = [
                    ("number", seal.number.to_string()),
                    ("date", date(&seal.at)),
                ];
                notes.push(Note::new(Said::OutsideBegins, &values));
            }
        }
        let greatest = outside.seals().map(|seal| seal.number).max();
        if last.is_some_and(|last| !self.there.contains(&last.hash)) {
            let greatest = greatest.unwrap_or_default().to_string();
            notes.push(Note::new(Said::OutsideBehind, &[("outside", greatest)]));
        }
        let without_list = outside
            .copies()
            .filter(|(_, copy)| copy.list == List::None)
            .count();
        for (said, count) in [
            (Said::NotJoined, self.unjoined.len()),
            (Said::NoList, without_list),
        ] {
            if count > 0 {
                notes.push(Note::new(said, &[("count", count.to_string())]));
            }
        }
        notes
    }
}
