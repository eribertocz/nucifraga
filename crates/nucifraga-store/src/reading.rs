//! Reads what is stored, and never gives something damaged (FMT-3.2, FMT-3.9, STO-4.12).

use nucifraga_contracts::Hash;
use nucifraga_contracts::types::stored_event_1::StoredEvent;
use nucifraga_ports::{EventNumber, Known, StoreFailure, StreamName};

use crate::batch::{self, BYTES_OF_BATCH, End};
use crate::directory::unavailable;
use crate::files::{Files, found};
use crate::layout::{self, damaged};

/// The name of the first batch of any stream.
const FIRST: &str = "000000000001";

/// The events after what is known. They are read by whole batches, until they are as much as the largest one.
pub(crate) fn events(
    files: &Files,
    stream: &StreamName,
    after: Known,
) -> Result<Vec<StoredEvent>, StoreFailure> {
    let batches = batches(files, stream)?;
    let known = batches.partition_point(|from| Known::UpTo(*from) <= after);
    let mut events = Vec::new();
    let mut end = None;
    let mut bytes: usize = 0;
    // From the batch that holds what is known, to see that the next one follows it.
    for from in batches.iter().skip(known.saturating_sub(1)) {
        let read = batch(files, stream, *from, end.as_ref())?;
        end = Some(read.end);
        let new = read.events.into_iter();
        events.extend(new.filter(|event| Known::UpTo(event.n) > after));
        bytes = bytes.saturating_add(read.bytes);
        if bytes >= BYTES_OF_BATCH && !events.is_empty() {
            break;
        }
    }
    Ok(events)
}

/// Where a stream ends. Nothing, if it has no events.
pub(crate) fn end(files: &Files, stream: &StreamName) -> Result<Option<End>, StoreFailure> {
    let batches = batches(files, stream)?;
    let last = batches.last().map(|from| batch(files, stream, *from, None));
    Ok(last.transpose()?.map(|read| read.end))
}

/// A blob, if there is one with this name.
pub(crate) fn blob(
    files: &Files,
    stream: &StreamName,
    name: &Hash,
) -> Result<Option<Vec<u8>>, StoreFailure> {
    let path = layout::blob(stream, name);
    let stored = found(files.disk.read(&files.at(&path))).map_err(unavailable)?;
    match stored {
        Some(stored) if Hash::of_bytes(&stored) != *name => Err(damaged(&path)),
        stored => Ok(stored),
    }
}

struct Read {
    events: Vec<StoredEvent>,
    end: End,
    bytes: usize,
}

/// The numbers of the batches of a stream, in their order. The first one is 1, or something is missing.
fn batches(files: &Files, stream: &StreamName) -> Result<Vec<EventNumber>, StoreFailure> {
    let folder = layout::stream(stream);
    let names = files.names(&folder).map_err(unavailable)?;
    let batches = names
        .iter()
        .filter_map(|name| layout::number_of_batch(name));
    let batches: Vec<EventNumber> = batches.collect();
    match batches.first() {
        Some(first) if first.get() != 1 => Err(damaged(&format!("{folder}/{FIRST}"))),
        _ => Ok(batches),
    }
}

/// A batch, after the end of the one before it. Without that end, only its first event is not compared with anything.
fn batch(
    files: &Files,
    stream: &StreamName,
    from: EventNumber,
    before: Option<&End>,
) -> Result<Read, StoreFailure> {
    let path = |number| format!("{}/{}", layout::stream(stream), layout::batch(number));
    if let Some(next) = before.and_then(|end| end.next().ok())
        && next < from
    {
        return Err(damaged(&path(next)));
    }
    let (path, place) = (path(from), files.at(&path(from)));
    let length = files.disk.length(&place).map_err(unavailable)?;
    if usize::try_from(length).is_ok_and(|length| length <= BYTES_OF_BATCH) {
        let object = files.disk.read(&place).map_err(unavailable)?;
        let events = batch::read(stream.kind, &object);
        let read = events.and_then(|events| {
            let end = batch::follow(&before_batch(stream, from, before, &events)?, &events)?;
            let bytes = object.len();
            Some(Read { events, end, bytes })
        });
        return read.ok_or_else(|| damaged(&path));
    }
    Err(damaged(&path))
}

/// The end that a batch has to follow. That of nothing is always known; another one is believed if nobody gives it.
fn before_batch(
    stream: &StreamName,
    from: EventNumber,
    before: Option<&End>,
    events: &[StoredEvent],
) -> Option<End> {
    match before {
        Some(end) => Some(end.clone()),
        None if from.get() == 1 => End::of_nothing(stream).ok(),
        None => Some(End {
            last: Known::UpTo(EventNumber::new(from.get().saturating_sub(1)).ok()?),
            hash: events.first()?.previous.clone(),
        }),
    }
}
