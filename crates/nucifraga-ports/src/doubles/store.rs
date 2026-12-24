use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use nucifraga_contracts::{Hash, Identifier};

use crate::{
    Appended, Batch, Blob, Body, Clock, Event, EventNumber, Owner, PersonalKey, Room, Store,
    StoreFailure, StreamName,
};

/// A store that is lost when the program ends. It closes nothing with a key, and only knows whose each thing is.
pub struct MemoryStore<C> {
    clock: C,
    replica: Identifier,
    kept: Mutex<Kept>,
}

#[derive(Default)]
struct Kept {
    streams: BTreeMap<StreamName, Vec<(Owner, Event)>>,
    blobs: BTreeMap<Hash, (Owner, Vec<u8>)>,
    space: Space,
}

#[derive(Default, Eq, PartialEq)]
enum Space {
    #[default]
    Enough,
    OnlyForLastActs,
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

    fn kept(&self) -> MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Kept {
    fn has_room(&self, room: Room) -> Result<(), StoreFailure> {
        if self.space == Space::Enough || room == Room::LastActs {
            Ok(())
        } else {
            Err(StoreFailure::Unavailable)
        }
    }
}

impl<C: Clock> Store for MemoryStore<C> {
    fn read(&self, stream: &StreamName, after: EventNumber) -> Result<Vec<Event>, StoreFailure> {
        let kept = self.kept();
        let events = kept.streams.get(stream).into_iter().flatten();
        let events = events.map(|(_, event)| event);
        Ok(events
            .filter(|event| event.number > after)
            .cloned()
            .collect())
    }

    fn append(&self, batch: &Batch) -> Result<Appended, StoreFailure> {
        let mut kept = self.kept();
        kept.has_room(batch.room)?;
        let events = kept.streams.get(&batch.stream);
        let last = events.and_then(|events| events.last());
        let end = last.map_or(0, |(_, event)| event.number.get());
        if end != batch.after.get() {
            return Ok(Appended::EndsElsewhere);
        }
        let mut last = batch.after;
        let mut written = Vec::new();
        for event in batch.events.items() {
            last = EventNumber::new(last.get().saturating_add(1))
                .map_err(|_| StoreFailure::TooLarge)?;
            let event = Event {
                number: last,
                at: self.clock.now(),
                replica: self.replica.clone(),
                schema_version: event.schema_version,
                body: Body::Readable(event.body.clone()),
            };
            written.push((batch.owner.clone(), event));
        }
        let events = kept.streams.entry(batch.stream.clone()).or_default();
        events.extend(written);
        Ok(Appended::Written(last))
    }

    fn delete(&self, stream: &StreamName) -> Result<(), StoreFailure> {
        self.kept().streams.remove(stream);
        Ok(())
    }

    fn keep(&self, blob: Blob<'_>) -> Result<Hash, StoreFailure> {
        let mut kept = self.kept();
        kept.has_room(blob.room)?;
        let name = Hash::of_bytes(blob.content);
        let content = (blob.owner.clone(), blob.content.to_vec());
        kept.blobs.insert(name.clone(), content);
        Ok(name)
    }

    fn blob(&self, name: &Hash) -> Result<Option<Vec<u8>>, StoreFailure> {
        let kept = self.kept();
        Ok(kept.blobs.get(name).map(|(_, content)| content.clone()))
    }

    fn destroy(&self, key: &PersonalKey) -> Result<(), StoreFailure> {
        let mut kept = self.kept();
        for (owner, event) in kept.streams.values_mut().flatten() {
            if is_closed_by(owner, key) {
                event.body = Body::Destroyed;
            }
        }
        kept.blobs.retain(|_, (owner, _)| !is_closed_by(owner, key));
        Ok(())
    }
}

/// By its own key, or by that of the person, which closes those of their things.
fn is_closed_by(owner: &Owner, key: &PersonalKey) -> bool {
    match owner {
        Owner::Nobody | Owner::Company => false,
        Owner::Person(own) => own == key || (own.person == key.person && key.thing.is_none()),
    }
}
