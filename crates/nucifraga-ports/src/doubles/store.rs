use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, MutexGuard, PoisonError};

use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::types::stored_event_1::{StoredEvent, StoredEventBody};
use nucifraga_contracts::{Hash, Identifier, Shape, Text, hash};

use crate::{
    Appended, Batch, Begun, Blob, Clock, Content, Event, EventNumber, Kept, Known, NewEvent, Owner,
    PersonalKey, Room, Store, StoreFailure, StreamName, Written,
};

/// The most that an event and a batch have (FMT-3.2). Here they are measured by what they say.
const BYTES_OF_EVENT: usize = 1 << 20;
const BYTES_OF_BATCH: usize = 8 << 20;

/// A store that is lost when the program ends. It closes nothing with a key, and only knows whose each thing is.
pub struct MemoryStore<C> {
    clock: C,
    replica: Identifier,
    kept: Mutex<Everything>,
}

#[derive(Default)]
struct Everything {
    streams: BTreeMap<StreamName, Stream>,
    /// The keys of things that were made. A key stays when its stream is deleted.
    made: BTreeSet<PersonalKey>,
    /// The keys of things that were destroyed: one of these is never made again.
    destroyed: BTreeSet<PersonalKey>,
    space: Space,
}

#[derive(Default)]
struct Stream {
    events: Vec<(Owner, Event)>,
    /// The last event before where it begins, if it was said.
    begins_after: Option<EventNumber>,
    blobs: BTreeMap<Hash, (Owner, Content<Vec<u8>>)>,
}

#[derive(Default, Eq, PartialEq)]
enum Space {
    #[default]
    Enough,
    OnlyForLastActs,
}

enum Key {
    InUse,
    Destroyed,
}

impl<C> MemoryStore<C> {
    /// An empty one, which writes the events with this clock and as this replica.
    pub fn new(clock: C, replica: Identifier) -> Self {
        Self {
            clock,
            replica,
            kept: Mutex::default(),
        }
    }

    /// From now on, it has room only for the last acts.
    pub fn fill(&self) {
        self.kept().space = Space::OnlyForLastActs;
    }

    fn kept(&self) -> MutexGuard<'_, Everything> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Stream {
    /// Those that are read.
    fn events(&self) -> impl Iterator<Item = &Event> {
        let events = self.events.iter().map(|(_, event)| event);
        events.filter(|event| Some(event.number) > self.begins_after)
    }

    fn last(&self) -> Option<EventNumber> {
        self.events.last().map(|(_, event)| event.number)
    }
}

impl<C: Clock> MemoryStore<C> {
    /// An event in the place that follows, as it would be stored, in clear.
    fn event(
        &self,
        stream: &StreamName,
        number: EventNumber,
        previous: Hash,
        event: &NewEvent,
    ) -> Option<Event> {
        let stored = StoredEvent {
            at: self.clock.now(),
            body: StoredEventBody::Clear(event.body.clone()),
            contract_version: Text::ours("1.0.0").ok()?,
            kind: stream.kind,
            n: number,
            previous,
            replica: self.replica.clone(),
            schema_version: event.schema_version,
        };
        Some(Event {
            number,
            hash: hash(&stored),
            at: stored.at,
            replica: stored.replica,
            schema_version: event.schema_version,
            body: Content::Readable(event.body.clone()),
        })
    }
}

impl Everything {
    fn has_room(&self, room: Room) -> Result<(), StoreFailure> {
        if self.space == Space::Enough || room == Room::LastActs {
            Ok(())
        } else {
            Err(StoreFailure::Unavailable)
        }
    }

    /// Takes the key of an owner, and makes it the first time.
    fn take_key(&mut self, owner: &Owner) -> Key {
        match owner {
            Owner::Person(key) if self.destroyed.contains(key) => return Key::Destroyed,
            Owner::Person(key) if key.thing().is_some() => {
                self.made.insert(key.clone());
            }
            _ => {}
        }
        Key::InUse
    }
}

impl<C: Clock> Store for MemoryStore<C> {
    fn read(&self, stream: &StreamName, after: Known) -> Result<Vec<Event>, StoreFailure> {
        let kept = self.kept();
        let events = kept.streams.get(stream).into_iter();
        let events = events.flat_map(Stream::events);
        let next = events.filter(|event| Known::UpTo(event.number) > after);
        Ok(next.cloned().collect())
    }

    fn first(&self, stream: &StreamName) -> Result<Option<EventNumber>, StoreFailure> {
        let kept = self.kept();
        let first = kept.streams.get(stream).and_then(|one| one.events().next());
        Ok(first.map(|event| event.number))
    }

    fn streams(&self, kind: StreamKind) -> Result<Vec<StreamName>, StoreFailure> {
        let kept = self.kept();
        let streams = kept.streams.iter();
        let streams = streams.filter(|(name, one)| name.kind == kind && one.last().is_some());
        Ok(streams.map(|(name, _)| name.clone()).collect())
    }

    fn append(&self, batch: &Batch) -> Result<Appended, StoreFailure> {
        is_admitted(batch)?;
        let mut kept = self.kept();
        kept.has_room(batch.room)?;
        if let Key::Destroyed = kept.take_key(&batch.owner) {
            return Ok(Appended::KeyDestroyed);
        }
        let stream = kept.streams.entry(batch.stream.clone()).or_default();
        let last = stream.last();
        if last.map_or(Known::Nothing, Known::UpTo) != batch.after {
            return Ok(Appended::EndsElsewhere);
        }
        let before = stream.events.last().map(|(_, event)| event.hash.clone());
        let Some(mut previous) = before.or_else(|| batch.previous_of_first()) else {
            return Ok(Appended::NotTheStart);
        };
        let mut last = last.map_or(0, EventNumber::get);
        let mut hashes = Vec::new();
        for event in batch.events.items() {
            last = last.saturating_add(1);
            let number = EventNumber::new(last).map_err(|_| StoreFailure::TooLarge)?;
            let event = self.event(&batch.stream, number, previous, event);
            let event = event.ok_or(StoreFailure::Unavailable)?;
            previous = event.hash.clone();
            hashes.push(event.hash.clone());
            stream.events.push((batch.owner.clone(), event));
        }
        let last = EventNumber::new(last).map_err(|_| StoreFailure::TooLarge)?;
        Ok(Appended::Written(Written { last, hashes }))
    }

    fn begin_after(&self, replica: &Identifier, last: EventNumber) -> Result<Begun, StoreFailure> {
        let mut kept = self.kept();
        let chain = kept.streams.get_mut(&StreamName::audit(replica));
        let Some(chain) = chain.filter(|chain| chain.last() > Some(last)) else {
            return Ok(Begun::NothingFollows);
        };
        chain.begins_after = chain.begins_after.max(Some(last));
        Ok(Begun::Said)
    }

    fn delete_beginning(&self, replica: &Identifier) -> Result<(), StoreFailure> {
        let mut kept = self.kept();
        if let Some(chain) = kept.streams.get_mut(&StreamName::audit(replica)) {
            let last = chain.begins_after;
            let stays = |(_, event): &(Owner, Event)| Some(event.number) > last;
            chain.events.retain(stays);
        }
        Ok(())
    }

    fn delete(&self, stream: &StreamName) -> Result<(), StoreFailure> {
        self.kept().streams.remove(stream);
        Ok(())
    }

    fn keep(&self, blob: Blob<'_>) -> Result<Kept, StoreFailure> {
        let mut kept = self.kept();
        kept.has_room(blob.room)?;
        if let Key::Destroyed = kept.take_key(blob.owner) {
            return Ok(Kept::KeyDestroyed);
        }
        let name = name_of(blob);
        let content = Content::Readable(blob.content.to_vec());
        let stream = kept.streams.entry(blob.stream.clone()).or_default();
        stream
            .blobs
            .insert(name.clone(), (blob.owner.clone(), content));
        Ok(Kept::As(name))
    }

    fn blob(
        &self,
        stream: &StreamName,
        name: &Hash,
    ) -> Result<Option<Content<Vec<u8>>>, StoreFailure> {
        let kept = self.kept();
        let blob = kept.streams.get(stream).and_then(|one| one.blobs.get(name));
        Ok(blob.map(|(_, content)| content.clone()))
    }

    fn delete_blob(&self, stream: &StreamName, name: &Hash) -> Result<(), StoreFailure> {
        if let Some(stream) = self.kept().streams.get_mut(stream) {
            stream.blobs.remove(name);
        }
        Ok(())
    }

    fn destroy(&self, key: &PersonalKey) -> Result<(), StoreFailure> {
        let mut kept = self.kept();
        for stream in kept.streams.values_mut() {
            for (owner, event) in &mut stream.events {
                if is_closed_by(owner, key) {
                    event.body = Content::Destroyed;
                }
            }
            for (owner, content) in stream.blobs.values_mut() {
                if is_closed_by(owner, key) {
                    *content = Content::Destroyed;
                }
            }
        }
        if key.thing().is_some() {
            kept.destroyed.insert(key.clone());
        } else {
            let made = kept
                .made
                .iter()
                .filter(|made| made.person() == key.person());
            let mut made: BTreeSet<PersonalKey> = made.cloned().collect();
            kept.destroyed.append(&mut made);
        }
        Ok(())
    }
}

fn is_admitted(batch: &Batch) -> Result<(), StoreFailure> {
    let events = batch.events.items().iter();
    let sizes = events.map(|event| event.body.to_json().canonical().len());
    let (longest, all) = sizes.fold((0, 0_usize), |(longest, all), size| {
        (size.max(longest), all.saturating_add(size))
    });
    if longest > BYTES_OF_EVENT || all > BYTES_OF_BATCH {
        Err(StoreFailure::TooLarge)
    } else {
        Ok(())
    }
}

/// The hash of the owner and the content. In a true store it is that of the bytes closed with their key, so there too
/// two owners never have the same blob.
fn name_of(blob: Blob<'_>) -> Hash {
    let owner = match blob.owner {
        Owner::Nobody => String::new(),
        Owner::Company => "company".to_owned(),
        Owner::Person(key) => {
            let thing = key.thing().map_or("", |thing| thing.as_str());
            format!("{}/{thing}", key.person().as_str())
        }
    };
    Hash::of_bytes(&[owner.as_bytes(), b"\n", blob.content].concat())
}

/// By its own key, or by that of the person, which closes those of their things.
fn is_closed_by(owner: &Owner, key: &PersonalKey) -> bool {
    match owner {
        Owner::Nobody | Owner::Company => false,
        Owner::Person(own) => own == key || (own.person() == key.person() && key.thing().is_none()),
    }
}
