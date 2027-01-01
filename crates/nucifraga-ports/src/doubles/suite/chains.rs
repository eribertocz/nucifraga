//! The hashes with which events follow one another, and the chains of the record (FMT-3.3, FMT-4.1, FMT-4.4).

use nucifraga_contracts::types::audit_start_1::AuditStart;
use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::types::stored_event_1::{
    StoredEvent, StoredEventBody, StoredEventBodyClear,
};
use nucifraga_contracts::{Hash, Identifier, List, Refusal, Shape, Text, Whole, hash};

use super::tried::{events, known, name};
use super::{Broken, equal};
use crate::{
    Appended, Batch, Begun, Content, Event, EventNumber, Known, NewEvent, Owner, Room, Store,
    StoreFailure, StreamName, Written,
};

/// Writes these events in clear.
fn append(
    store: &dyn Store,
    stream: &StreamName,
    after: i64,
    events: List<NewEvent, 1, 500>,
) -> Result<Appended, Broken> {
    Ok(store.append(&Batch {
        stream: stream.clone(),
        after: known(after)?,
        owner: Owner::Nobody,
        room: Room::Common,
        events,
    })?)
}

fn written(appended: Appended) -> Result<Written, Broken> {
    match appended {
        Appended::Written(written) => Ok(written),
        _ => Err(Broken::Promise("what follows the last event is written")),
    }
}

/// All the events of a stream, each read after the one before.
fn all(store: &dyn Store, stream: &StreamName) -> Result<Vec<Event>, StoreFailure> {
    let mut all: Vec<Event> = Vec::new();
    loop {
        let after = all
            .last()
            .map_or(Known::Nothing, |last| Known::UpTo(last.number));
        let next = store.read(stream, after)?;
        // One that does not advance would never end.
        if next.iter().all(|event| Known::UpTo(event.number) <= after) {
            return Ok(all);
        }
        all.extend(next);
    }
}

/// The hash of an event in clear, calculated from what the store says of it.
fn hash_of(stream: &StreamName, event: &Event, previous: Hash) -> Result<Option<Hash>, Refusal> {
    let Content::Readable(body) = &event.body else {
        return Ok(None);
    };
    Ok(Some(hash(&StoredEvent {
        at: event.at.clone(),
        body: StoredEventBody::Clear(body.clone()),
        contract_version: Text::ours("1.0.0")?,
        kind: stream.kind,
        n: event.number,
        previous,
        replica: event.replica.clone(),
        schema_version: event.schema_version,
    })))
}

/// Whether each event has the hash of what it says, with that of the one before inside, and the first one this.
fn are_linked(
    stream: &StreamName,
    events: &[Event],
    hashes: &[Hash],
    mut previous: Hash,
) -> Result<(), Broken> {
    let promise = "an event has the hash of what is stored, which names the one before it";
    equal(&events.len(), &hashes.len(), promise)?;
    for (event, told) in events.iter().zip(hashes) {
        equal(&event.hash, told, promise)?;
        let expected = hash_of(stream, event, previous)?;
        equal(&Some(event.hash.clone()), &expected, promise)?;
        previous = event.hash.clone();
    }
    Ok(())
}

pub(super) fn hashes(store: &dyn Store) -> Result<(), Broken> {
    let stream = name("linked")?;
    let mut hashes = written(append(store, &stream, 0, events(&["a", "b"])?)?)?.hashes;
    hashes.extend(written(append(store, &stream, 2, events(&["a"])?)?)?.hashes);
    let first = stream.previous_of_first(None);
    let first = first.ok_or(Broken::Promise("a stream has a start"))?;
    are_linked(&stream, &all(store, &stream)?, &hashes, first)
}

/// The start of the chain of a replica, after a seal or without any.
fn start(replica: &Identifier, seal: Option<&str>) -> Result<AuditStart, Refusal> {
    Ok(AuditStart {
        contract_version: Text::ours("1.0.0")?,
        installation: Text::ours("3f0c8a52-7d1e-4b6a-9c35-0e2f4a6b8c1d")?,
        replica: replica.clone(),
        seal: seal.map(Text::ours).transpose()?,
    })
}

/// The start, and then these texts.
fn chain(start: &AuditStart, said: &[&str]) -> Result<List<NewEvent, 1, 500>, Refusal> {
    let first = NewEvent {
        schema_version: Whole::new(1)?,
        body: StoredEventBodyClear::from_json(start.to_json())?,
    };
    let mut all = vec![first];
    if !said.is_empty() {
        all.extend(events(said)?.items().iter().cloned());
    }
    List::new(all)
}

pub(super) fn begins_with_its_start(store: &dyn Store) -> Result<(), Broken> {
    let seal = "ab".repeat(32);
    for (replica, seal) in [("without-a-seal", None), ("with-a-seal", Some(&*seal))] {
        let replica = Identifier::ours(replica)?;
        let (stream, start) = (StreamName::audit(&replica), start(&replica, seal)?);
        let hashes = written(append(store, &stream, 0, chain(&start, &["a"])?)?)?.hashes;
        are_linked(&stream, &all(store, &stream)?, &hashes, hash(&start))?;
    }
    Ok(())
}

pub(super) fn only_its_start(store: &dyn Store) -> Result<(), Broken> {
    let promise = "a chain of the record begins only with the start of its replica";
    let replica = Identifier::ours("not-begun")?;
    let stream = StreamName::audit(&replica);
    let of_another = start(&Identifier::ours("another")?, None)?;
    for events in [events(&["a"])?, chain(&of_another, &[])?] {
        let answer = append(store, &stream, 0, events)?;
        equal(&answer, &Appended::NotTheStart, promise)?;
    }
    // What anybody with the storage has to be able to verify is not closed (FMT-3.3).
    let closed = store.append(&Batch {
        stream: stream.clone(),
        after: Known::Nothing,
        owner: Owner::Company,
        room: Room::Common,
        events: chain(&start(&replica, None)?, &[])?,
    })?;
    equal(&closed, &Appended::NotTheStart, promise)?;
    equal(&store.first(&stream)?, &None, promise)
}

/// No other case writes in this kind.
pub(super) fn listed(store: &dyn Store) -> Result<(), Broken> {
    let promise = "the streams of a kind that have events are listed in order";
    let of = |id: &str| {
        Identifier::ours(id).map(|id| StreamName {
            kind: StreamKind::Notices,
            id,
        })
    };
    equal(&store.streams(StreamKind::Notices)?, &Vec::new(), promise)?;
    let [one, two, three] = [of("c")?, of("a")?, of("b")?];
    for stream in [&one, &two, &three] {
        written(append(store, stream, 0, events(&["a"])?)?)?;
    }
    store.delete(&three)?;
    let listed = store.streams(StreamKind::Notices)?;
    equal(&listed, &vec![two, one], promise)
}

/// The chain of a replica with five events, written two and three at a time, with the hash of each one.
fn five(store: &dyn Store, replica: &str) -> Result<(Identifier, Vec<Hash>), Broken> {
    let replica = Identifier::ours(replica)?;
    let (stream, start) = (StreamName::audit(&replica), start(&replica, None)?);
    let mut hashes = written(append(store, &stream, 0, chain(&start, &["a"])?)?)?.hashes;
    let rest = written(append(store, &stream, 2, events(&["b", "c", "d"])?)?)?;
    hashes.extend(rest.hashes);
    Ok((replica, hashes))
}

/// Sees that a chain has only what follows this event, and that it goes on from its end.
fn begins_after(
    store: &dyn Store,
    stream: &StreamName,
    gone: usize,
    hashes: &[Hash],
) -> Result<(), Broken> {
    let promise = "a chain begins after what was taken away, and the rest stays the same";
    let events = all(store, stream)?;
    let found: Vec<&Hash> = events.iter().map(|event| &event.hash).collect();
    let stay: Vec<&Hash> = hashes.iter().skip(gone).collect();
    equal(&found, &stay, promise)?;
    let first = events.first().map(|event| event.number);
    equal(&store.first(stream)?, &first, promise)?;
    let next = i64::try_from(gone).unwrap_or_default().saturating_add(1);
    equal(&first.map(EventNumber::get), &Some(next), promise)
}

pub(super) fn loses_its_beginning(store: &dyn Store) -> Result<(), Broken> {
    let (replica, mut hashes) = five(store, "shortened")?;
    let stream = StreamName::audit(&replica);
    begins_after(store, &stream, 0, &hashes)?;
    // Saying a later one before, or an earlier one after, does not change what goes.
    store.begin_after(&replica, EventNumber::new(4)?)?;
    begins_after(store, &stream, 0, &hashes)?;
    // All that was written together goes.
    let second = EventNumber::new(2)?;
    for _ in ["the first time", "again"] {
        let begun = store.begin_after(&replica, second)?;
        let promise = "it is said where a chain is going to begin";
        equal(&begun, &Begun::After(second), promise)?;
        begins_after(store, &stream, 0, &hashes)?;
    }
    for _ in ["the first time", "again"] {
        store.delete_beginning(&replica, second)?;
        begins_after(store, &stream, 2, &hashes)?;
    }
    let first = EventNumber::new(1)?;
    let promise = "what is already before the beginning changes nothing";
    equal(
        &store.begin_after(&replica, first)?,
        &Begun::NothingGoes,
        promise,
    )?;
    store.delete_beginning(&replica, first)?;
    begins_after(store, &stream, 2, &hashes)?;
    // In the middle of it, it is of the store whether a part goes.
    let mut gone = 2;
    if let Begun::After(last) = store.begin_after(&replica, EventNumber::new(4)?)? {
        let is_earlier = (3..=4).contains(&last.get());
        equal(&is_earlier, &true, "no more goes than what was asked for")?;
        begins_after(store, &stream, gone, &hashes)?;
        store.delete_beginning(&replica, last)?;
        gone = usize::try_from(last.get()).unwrap_or_default();
    }
    hashes.extend(written(append(store, &stream, 5, events(&["e"])?)?)?.hashes);
    begins_after(store, &stream, gone, &hashes)
}

pub(super) fn keeps_an_event(store: &dyn Store) -> Result<(), Broken> {
    let promise = "a chain never begins where nothing follows";
    let (replica, hashes) = five(store, "never-empty")?;
    for last in [5, 6] {
        let last = EventNumber::new(last)?;
        let begun = store.begin_after(&replica, last)?;
        equal(&begun, &Begun::NothingGoes, promise)?;
        store.delete_beginning(&replica, last)?;
        begins_after(store, &StreamName::audit(&replica), 0, &hashes)?;
    }
    let (nobody, last) = (Identifier::ours("never-was")?, EventNumber::new(1)?);
    let begun = store.begin_after(&nobody, last)?;
    equal(&begun, &Begun::NothingGoes, promise)?;
    store.delete_beginning(&nobody, last)?;
    equal(&store.first(&StreamName::audit(&nobody))?, &None, promise)
}
