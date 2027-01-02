//! What any store has to fulfil (STO-1.1, ARC-3.6). Whoever writes one runs both lists over an empty one.

mod blobs;
mod chains;
mod events;
mod keys;
mod tried;

use nucifraga_contracts::Refusal;

use crate::{Store, StoreFailure};

/// Looks at one thing. It writes in streams and with keys that no other one uses, so all may run over the same store.
pub type Case = fn(&dyn Store) -> Result<(), Broken>;

/// Those of streams and blobs, each one with what it looks at. They ask nothing of the keys.
pub const CASES_WITHOUT_KEYS: [(&str, Case); 12] = [
    (
        "a stream is written only at its end",
        events::only_at_the_end,
    ),
    (
        "a stream is read from where it is known",
        events::from_what_is_known,
    ),
    ("what is too large is not written", events::too_large),
    ("a blob is of one stream", blobs::of_one_stream),
    (
        "a stream is deleted with its blobs",
        blobs::deleted_with_its_stream,
    ),
    ("a blob is deleted alone", blobs::deleted_alone),
    ("each event has its hash", chains::hashes),
    (
        "a chain of the record begins with its start",
        chains::begins_with_its_start,
    ),
    (
        "nothing else begins a chain of the record",
        chains::only_its_start,
    ),
    ("the streams of a kind are listed", chains::listed),
    (
        "a chain of the record loses its beginning",
        chains::loses_its_beginning,
    ),
    (
        "a chain of the record is never left without events",
        chains::keeps_an_event,
    ),
];

/// Those that need that each owner has a key.
pub const CASES_OF_KEYS: [(&str, Case); 5] = [
    ("two owners do not share a blob", keys::of_one_owner),
    (
        "the key of a thing closes only that thing",
        keys::of_a_thing,
    ),
    ("the key of a person closes their things", keys::of_a_person),
    ("nothing is written with a destroyed key", keys::destroyed),
    ("a key is destroyed before it is made", keys::never_made),
];

/// Why a store does not pass.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Broken {
    /// It does not do this.
    Promise(&'static str),
    /// It failed where nothing prevents it.
    Failed(StoreFailure),
    /// An example of this suite is badly written: it is not of the store.
    Example(Refusal),
}

impl From<StoreFailure> for Broken {
    fn from(failure: StoreFailure) -> Self {
        Self::Failed(failure)
    }
}

impl From<Refusal> for Broken {
    fn from(refusal: Refusal) -> Self {
        Self::Example(refusal)
    }
}

fn equal<T: PartialEq + ?Sized>(
    found: &T,
    expected: &T,
    promise: &'static str,
) -> Result<(), Broken> {
    if found == expected {
        Ok(())
    } else {
        Err(Broken::Promise(promise))
    }
}
