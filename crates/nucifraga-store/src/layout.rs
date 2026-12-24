//! The paths of the storage (FMT-3.1).

use nucifraga_contracts::{Hash, Word};
use nucifraga_ports::{EventNumber, StoreFailure, StoredPath, StreamName};

pub(crate) const FORMAT: &str = "format";
pub(crate) const INSTALLATION: &str = "installation";
pub(crate) const LOCK: &str = "lock";
/// A folder.
pub(crate) const RESERVE: &str = "reserve";
pub(crate) const STREAMS: &str = "streams";
pub(crate) const BLOBS: &str = "blobs";
/// In the folder of a stream: it is being deleted.
pub(crate) const GONE: &str = "gone";

const DIGITS_OF_A_BATCH: usize = 12;

/// `streams/<kind>/<id>`.
pub(crate) fn stream(name: &StreamName) -> String {
    of_stream(STREAMS, name)
}

/// `blobs/<kind>/<id>`.
pub(crate) fn blobs(name: &StreamName) -> String {
    of_stream(BLOBS, name)
}

/// `blobs/<kind>/<id>/<sha256>`.
pub(crate) fn blob(stream: &StreamName, name: &Hash) -> String {
    format!("{}/{}", blobs(stream), name.as_str())
}

/// The name of a batch, by the number of its first event.
pub(crate) fn batch(from: EventNumber) -> String {
    format!("{:0DIGITS_OF_A_BATCH$}", from.get())
}

/// The number of a batch, if this is the name of one.
pub(crate) fn number_of_batch(name: &str) -> Option<EventNumber> {
    let number = EventNumber::new(name.parse().ok()?).ok()?;
    (batch(number) == name).then_some(number)
}

/// That what has this path is damaged, or is missing.
pub(crate) fn damaged(path: &str) -> StoreFailure {
    of_path(path, StoreFailure::Damaged)
}

/// A failure of what has this path.
pub(crate) fn of_path(path: &str, failure: fn(StoredPath) -> StoreFailure) -> StoreFailure {
    // No path of this layout is longer than what a report admits.
    StoredPath::ours(path).map_or(StoreFailure::Unavailable, failure)
}

#[cfg(test)]
pub(crate) fn path(text: &str) -> StoredPath {
    StoredPath::ours(text).unwrap()
}

fn of_stream(what: &str, name: &StreamName) -> String {
    format!("{what}/{}/{}", name.kind.word(), name.id.as_str())
}
