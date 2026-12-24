//! Events that are written together, and how each one follows the one before it (FMT-3.2, FMT-3.3).

use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::types::stored_event_1::{StoredEvent, StoredEventBody};
use nucifraga_contracts::types::stream_start_1::StreamStart;
use nucifraga_contracts::{Hash, Identifier, List, Refusal, Shape, Text, UtcInstant, Whole, hash};
use nucifraga_ports::{EventNumber, Known, StoreFailure, StreamName};

use crate::summed::{content, summed};

/// The most that an event has, and an object with a batch, with its line (FMT-3.2).
const BYTES_OF_EVENT: usize = 1 << 20;
pub(crate) const BYTES_OF_BATCH: usize = 8 << 20;

type Events<T> = List<T, 1, 500>;

/// An event that is still to be written, with its body already closed with its key if it has one.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClosedEvent {
    /// The version of the schema of its body, by the kind of its stream.
    pub schema_version: Whole<1, 9_007_199_254_740_991>,
    /// What it says, as it is stored.
    pub body: StoredEventBody,
}

/// When events are written, and by whom.
pub(crate) struct Signature {
    pub(crate) at: UtcInstant,
    pub(crate) replica: Identifier,
}

/// The last event of a stream, or of a part of it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct End {
    pub(crate) last: Known,
    /// What the next event says in `previous`.
    pub(crate) hash: Hash,
}

impl End {
    /// That of a stream without events.
    ///
    /// # Errors
    ///
    /// None: the version of the contract is one.
    pub(crate) fn of_nothing(stream: &StreamName) -> Result<Self, Refusal> {
        let start = StreamStart {
            contract_version: Text::ours("1.0.0")?,
            id: stream.id.clone(),
            kind: stream.kind,
        };
        Ok(Self {
            last: Known::Nothing,
            hash: hash(&start),
        })
    }

    /// The number of the event that follows it.
    pub(crate) fn next(&self) -> Result<EventNumber, Refusal> {
        let last = match self.last {
            Known::Nothing => 0,
            Known::UpTo(number) => number.get(),
        };
        EventNumber::new(last.saturating_add(1))
    }

    fn of_event(event: &StoredEvent) -> Self {
        Self {
            last: Known::UpTo(event.n),
            hash: hash(event),
        }
    }

    fn is_followed_by(&self, event: &StoredEvent) -> bool {
        self.next() == Ok(event.n) && self.hash == event.previous
    }
}

/// The object of a batch that follows this end, and where the stream ends with it.
///
/// # Errors
///
/// An event or the batch is too large.
pub(crate) fn write(
    kind: StreamKind,
    after: &End,
    events: &Events<ClosedEvent>,
    signature: &Signature,
) -> Result<(Vec<u8>, End), StoreFailure> {
    let mut end = after.clone();
    let mut stored = Vec::new();
    for ClosedEvent {
        schema_version,
        body,
    } in events.items()
    {
        let event = StoredEvent {
            at: signature.at.clone(),
            body: body.clone(),
            contract_version: Text::ours("1.0.0").map_err(|_| StoreFailure::TooLarge)?,
            kind,
            n: end.next().map_err(|_| StoreFailure::TooLarge)?,
            previous: end.hash,
            replica: signature.replica.clone(),
            schema_version: *schema_version,
        };
        end = End::of_event(&event);
        stored.push(event);
    }
    let object = summed(&list(&stored).ok_or(StoreFailure::TooLarge)?);
    if object.len() > BYTES_OF_BATCH {
        return Err(StoreFailure::TooLarge);
    }
    Ok((object, end))
}

/// The events of the object of a batch, if it is one that `write` gives.
pub(crate) fn read(kind: StreamKind, object: &[u8]) -> Option<Vec<StoredEvent>> {
    let content = content(object)?;
    let events = Events::<StoredEvent>::read(content).ok()?;
    let events = events.items().to_vec();
    let is_of_kind = events.iter().all(|event| event.kind == kind);
    let is_exact = list(&events).as_deref() == Some(content);
    (is_of_kind && is_exact && object.len() <= BYTES_OF_BATCH).then_some(events)
}

/// Where a stream ends after these events. Nothing, if one does not follow the one before it.
pub(crate) fn follow(after: &End, events: &[StoredEvent]) -> Option<End> {
    events.iter().try_fold(after.clone(), |end, event| {
        end.is_followed_by(event).then(|| End::of_event(event))
    })
}

/// The canonical form of a list of events, written one by one to see how long each one is. Nothing, if one is too long.
fn list(events: &[StoredEvent]) -> Option<Vec<u8>> {
    let events: Vec<Vec<u8>> = events
        .iter()
        .map(|event| event.to_json().canonical())
        .collect();
    let are_short = events.iter().all(|event| event.len() <= BYTES_OF_EVENT);
    are_short.then(|| [b"[", events.join(&b","[..]).as_slice(), b"]"].concat())
}
