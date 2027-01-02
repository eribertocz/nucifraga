//! The events of a stream, in their batches and packs (FMT-3.2, FMT-3.8).

use std::path::Path;

use serde_json::Value;

use crate::canonical;
use crate::disk::{self, Found, Refused};
use crate::record::{Event, number};
use crate::schema::{Schemas, is_month, is_number};

const EVENTS: usize = 500;
const MEBIBYTE: usize = 1024 * 1024;
const BATCH: usize = 8 * MEBIBYTE;
/// How many times a folder is read again because what it named is no longer there: the service was packing it.
const TIMES: usize = 5;

/// What there is in a place of a stream.
pub(crate) enum Item {
    /// An object that is damaged, with its path inside the storage and, if its name says it, the number of its first event.
    Damaged {
        path: String,
        from: Option<u64>,
    },
    Stored(Stored),
}

/// An event in its place.
pub(crate) struct Stored {
    /// The number that it says, although the rest of it is wrong.
    pub(crate) n: Option<u64>,
    /// Nothing, if its form is wrong.
    pub(crate) event: Option<Event>,
    /// Whether its batch has the name of another event.
    pub(crate) misnamed: bool,
}

impl Stored {
    fn of(event: &Value, schemas: &Schemas) -> Self {
        Self {
            n: number(event, "n"),
            event: Event::read(event, schemas),
            misnamed: false,
        }
    }
}

/// An object of the stream: a pack, or a batch with the number of its name.
struct Object<'a> {
    name: &'a str,
    from: Option<u64>,
}

/// Every event of the stream that is in a folder of the storage, in the order of its packs and its batches. `path` is how
/// that folder is said.
pub(crate) fn read(
    storage: &Path,
    folder: &Path,
    path: &str,
    schemas: &Schemas,
) -> Result<Vec<Item>, Refused> {
    for _ in 0..TIMES {
        match once(storage, folder, path, schemas)? {
            Found::Nothing => {}
            Found::Unreadable => break,
            Found::Whole(items) => return Ok(items),
        }
    }
    let path = path.to_owned();
    Ok(vec![Item::Damaged { path, from: None }])
}

/// Nothing, if an object left while it was being read.
fn once(
    storage: &Path,
    folder: &Path,
    path: &str,
    schemas: &Schemas,
) -> Result<Found<Vec<Item>>, Refused> {
    let names = match disk::names(storage, folder)? {
        Found::Nothing => return Ok(Found::Whole(Vec::new())),
        Found::Unreadable => return Ok(Found::Unreadable),
        Found::Whole(names) => names,
    };
    let names: Vec<&str> = names.iter().filter_map(|name| name.to_str()).collect();
    let packs = names.iter().filter(|name| is_pack(name));
    let packs = packs.map(|name| Object { name, from: None });
    let batches = names.iter().filter_map(|name| {
        let from = Some(name.parse().ok().filter(|_| is_number(name, 12))?);
        Some(Object { name, from })
    });
    let mut items = Vec::new();
    let mut packed = 0;
    for object in packs.chain(batches) {
        // A batch that is already in a pack is worth nothing, and is deleted: nobody reads it.
        if object.from.is_some_and(|from| from <= packed) {
            continue;
        }
        let found = disk::file(storage, &folder.join(object.name))?;
        match found.and_then(|bytes| events(&bytes, &object)) {
            Found::Nothing => return Ok(Found::Nothing),
            Found::Unreadable => items.push(Item::Damaged {
                path: format!("{path}/{}", object.name),
                from: object.from,
            }),
            Found::Whole(events) => {
                let stored = events.iter().map(|event| Stored::of(event, schemas));
                let mut stored: Vec<Stored> = stored.collect();
                if let Some(first) = stored.first_mut() {
                    first.misnamed = object.from.is_some() && first.n != object.from;
                }
                if object.from.is_none() {
                    let numbers = stored.iter().filter_map(|one| one.n);
                    packed = numbers.fold(packed, u64::max);
                }
                items.extend(stored.into_iter().map(Item::Stored));
            }
        }
    }
    Ok(Found::Whole(items))
}

/// `pack-<yyyymm>`.
fn is_pack(name: &str) -> bool {
    name.strip_prefix("pack-").is_some_and(is_month)
}

/// The events of an object, if its line, its form and its size are right.
fn events(bytes: &[u8], object: &Object) -> Option<Vec<Value>> {
    let list = disk::proved(bytes)?;
    let Value::Array(events) = canonical::read(list)? else {
        return None;
    };
    let fits = object.from.is_none() || events.len() <= EVENTS && list.len() <= BATCH;
    let short = list.len() <= MEBIBYTE
        || events
            .iter()
            .all(|event| canonical::write(event).len() <= MEBIBYTE);
    (!events.is_empty() && fits && short).then_some(events)
}
