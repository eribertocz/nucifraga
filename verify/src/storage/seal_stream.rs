//! The seals of the storage, in the order of their events (the second part of FMT-4.11).

use std::path::Path;
use std::rc::Rc;

use serde_json::json;

use super::place;
use crate::disk::Refused;
use crate::fault::{Fault, Form};
use crate::hash::Hash;
use crate::record::{Order, Seal};
use crate::schema::Schemas;
use crate::seals::Seals;
use crate::stream::{self, Item};

const PATH: &str = "streams/seals/_";

/// A seal with the event that holds it.
pub(crate) struct Sealed {
    pub(crate) seal: Rc<Seal>,
    /// The hash of its event, and that of the one before as it says it.
    pub(crate) event: Hash,
    previous: Hash,
    /// Whether its batch has the name of another event.
    misnamed: bool,
}

pub(crate) struct SealStream {
    places: Vec<Place>,
}

/// What there is in each place of the stream.
enum Place {
    Damaged(String),
    /// With the number that it says. Nothing, if its form is wrong.
    Event(Option<u64>, Option<Sealed>),
}

impl SealStream {
    pub(crate) fn read(storage: &Path, schemas: &Schemas) -> Result<Self, Refused> {
        let items = stream::read(storage, Path::new(PATH), PATH, schemas)?.into_iter();
        let places = items.map(|item| match item {
            Item::Damaged { path, .. } => Place::Damaged(path),
            Item::Stored(stored) => {
                let misnamed = stored.misnamed;
                let event = stored.event.filter(|event| event.kind == "seals");
                let sealed = event.and_then(|event| {
                    Some(Sealed {
                        seal: Rc::new(Seal::read(&event.body, schemas)?),
                        event: event.hash,
                        previous: event.previous,
                        misnamed,
                    })
                });
                Place::Event(stored.n, sealed)
            }
        });
        Ok(Self {
            places: places.collect(),
        })
    }

    /// Every seal that can be read, in order.
    pub(crate) fn seals(&self) -> impl Iterator<Item = &Sealed> {
        self.places.iter().filter_map(|place| match place {
            Place::Event(_, Some(sealed)) => Some(sealed),
            Place::Event(_, None) | Place::Damaged(_) => None,
        })
    }

    pub(crate) fn last(&self) -> Option<&Rc<Seal>> {
        self.seals().last().map(|sealed| &sealed.seal)
    }

    /// The first thing broken. What comes after it is not looked at.
    pub(crate) fn fault(&self, seals: &Seals, installation: &str) -> Option<Fault> {
        let mut previous = beginning();
        let mut before: Option<&Seal> = None;
        // The instant of the seal of the last restore.
        let mut restored: Option<&str> = None;
        for (number, one) in (1_u64..).zip(&self.places) {
            let (n, held) = match one {
                Place::Damaged(path) => return Some(Fault::altered(path)),
                Place::Event(n, held) => (*n, held),
            };
            let path = place(PATH, number);
            if n != Some(number) && !self.has(number) {
                return Some(Fault::missing(path));
            }
            let held = held.as_ref().filter(|held| {
                n == Some(number) && Some(held.previous) == previous && !held.misnamed
            });
            let Some(Sealed { seal, event, .. }) = held else {
                return Some(Fault::altered(path));
            };
            if seal.before != before.map(|before| before.hash) {
                return Some(Fault::altered(path));
            }
            let fault = joins_later(seal, before, restored, &path)
                .filter(|_| seals.believes(seal) && seal.installation == installation)
                .or_else(|| seals.fault_of(seal, installation, &path));
            if fault.is_some() {
                return fault;
            }
            if seal.begins_again() {
                restored = Some(&seal.at);
            }
            previous = Some(*event);
            before = Some(seal);
        }
        None
    }

    fn has(&self, number: u64) -> bool {
        self.places
            .iter()
            .any(|place| matches!(place, Place::Event(n, _) if *n == Some(number)))
    }
}

/// A seal that joins what was not there yet when the last restore was made: that was cut, and not restored.
fn joins_later(
    seal: &Seal,
    before: Option<&Seal>,
    restored: Option<&str>,
    path: &str,
) -> Option<Fault> {
    let end = seal.outside().filter(|_| seal.has_order(Order::Joined))?;
    let later = restored.is_none_or(|restored| end.at.as_str() > restored);
    let form = Form::Cut {
        number: before.map_or(0, |before| before.number),
        outside: end.number,
    };
    later.then(|| Fault::new(path, form))
}

/// The `previous` of the first event (FMT-3.3).
fn beginning() -> Option<Hash> {
    Hash::of_document(&json!({
        "contract": "nucifraga.stream_start",
        "contract_version": "1.0.0",
        "kind": "seals",
        "id": "_",
    }))
}
