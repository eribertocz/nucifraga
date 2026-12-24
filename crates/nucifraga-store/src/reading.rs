//! Reads what is stored, and never gives something damaged (FMT-3.2, FMT-3.9, STO-4.12).

use nucifraga_contracts::Hash;
use nucifraga_contracts::types::stored_event_1::{StoredEvent, StoredEventBody};
use nucifraga_ports::{EventNumber, Known, StoreFailure, StreamName};

use crate::batch::{self, BYTES_OF_BATCH, End};
use crate::disk::Thing;
use crate::files::{Files, found};
use crate::layout::{self, KeyPath, damaged};
use crate::refusal::refused;
use crate::streams::LastBatch;

/// The name of the first batch of any stream.
const FIRST: &str = "000000000001";

/// Why a stream is not read.
#[derive(Debug)]
pub(crate) enum Unread {
    /// It was read, and it is wrong. It will not be right again by itself.
    Wrong(StoreFailure),
    /// The disk refuses it, which may pass.
    Refused(StoreFailure),
}

impl From<StoreFailure> for Unread {
    fn from(refused: StoreFailure) -> Self {
        Self::Refused(refused)
    }
}

/// That what has this path was read and is wrong, or is missing.
fn wrong(path: &str) -> Unread {
    Unread::Wrong(damaged(path))
}

/// The events after what is known. They are read by whole batches, until they are as much as the largest one.
pub(crate) fn events(
    files: &Files,
    stream: &StreamName,
    after: Known,
) -> Result<Vec<StoredEvent>, Unread> {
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

/// The last batch of a stream. Nothing, if it has no events.
pub(crate) fn end(files: &Files, stream: &StreamName) -> Result<Option<LastBatch>, Unread> {
    let batches = batches(files, stream)?;
    let last = batches.last().map(|from| {
        let end = batch(files, stream, *from, None)?.end;
        Ok(LastBatch { from: *from, end })
    });
    last.transpose()
}

/// The keys that closed the events of the last batch of a stream.
pub(crate) fn keys_of_last_batch(
    files: &Files,
    stream: &StreamName,
) -> Result<Vec<KeyPath>, Unread> {
    let batches = batches(files, stream)?;
    let Some(last) = batches.last() else {
        return Ok(Vec::new());
    };
    let events = batch(files, stream, *last, None)?.events.into_iter();
    let keys = events.filter_map(|event| match event.body {
        StoredEventBody::Encrypted(body) => Some(body.key),
        StoredEventBody::Clear(_) => None,
    });
    Ok(keys.collect())
}

/// Sees that a batch that was there still is.
pub(crate) fn is_there(
    files: &Files,
    stream: &StreamName,
    from: EventNumber,
) -> Result<(), Unread> {
    let path = path_of(stream, from);
    let looked = found(files.disk.look(&files.at(&path)));
    match looked.map_err(refused(&path))? {
        Some(Thing::File { .. }) => Ok(()),
        _ => Err(wrong(&path)),
    }
}

/// That the event with this number was read and does not open: its batch is wrong.
pub(crate) fn does_not_open(files: &Files, stream: &StreamName, number: EventNumber) -> Unread {
    match batches(files, stream) {
        Ok(batches) => {
            let before = batches.into_iter().take_while(|from| *from <= number);
            wrong(&path_of(stream, before.last().unwrap_or(number)))
        }
        Err(unread) => unread,
    }
}

/// A blob, if there is one with this name.
pub(crate) fn blob(
    files: &Files,
    stream: &StreamName,
    name: &Hash,
) -> Result<Option<Vec<u8>>, StoreFailure> {
    let (folder, path) = (layout::blobs(stream), layout::blob(stream, name));
    let stored = files.read(&folder, name.as_str(), usize::MAX);
    let stored = stored.map_err(refused(&path))?;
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
fn batches(files: &Files, stream: &StreamName) -> Result<Vec<EventNumber>, Unread> {
    let folder = layout::stream(stream);
    let names = files.names(&folder).map_err(refused(&folder))?;
    let batches = names
        .iter()
        .filter_map(|name| layout::number_of_batch(name));
    let batches: Vec<EventNumber> = batches.collect();
    match batches.first() {
        Some(first) if first.get() != 1 => Err(wrong(&format!("{folder}/{FIRST}"))),
        _ => Ok(batches),
    }
}

fn path_of(stream: &StreamName, from: EventNumber) -> String {
    format!("{}/{}", layout::stream(stream), layout::batch(from))
}

/// A batch, after the end of the one before it. Without that end, only its first event is not compared with anything.
fn batch(
    files: &Files,
    stream: &StreamName,
    from: EventNumber,
    before: Option<&End>,
) -> Result<Read, Unread> {
    if let Some(next) = before.and_then(|end| end.next().ok())
        && next < from
    {
        return Err(wrong(&path_of(stream, next)));
    }
    let path = path_of(stream, from);
    let folder = layout::stream(stream);
    let object = files.read(&folder, &layout::batch(from), BYTES_OF_BATCH);
    let object = object.map_err(refused(&path))?;
    let read = object.and_then(|object| {
        let events = batch::read(stream.kind, &object)?;
        let end = batch::follow(&before_batch(stream, from, before, &events)?, &events)?;
        let bytes = object.len();
        Some(Read { events, end, bytes })
    });
    read.ok_or_else(|| wrong(&path))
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
