use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, MutexGuard, PoisonError};

use nucifraga_contracts::{Hash, Identifier, Shape};

use crate::{
    Appended, Batch, Blob, Clock, Content, Event, EventNumber, Kept, Known, Owner, PersonalKey,
    Room, Store, StoreFailure, StreamName,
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
    /// The keys of things: one of these is never made again.
    destroyed: BTreeSet<PersonalKey>,
    space: Space,
}

#[derive(Default)]
struct Stream {
    events: Vec<(Owner, Event)>,
    blobs: BTreeMap<Hash, (Owner, Content<Vec<u8>>)>,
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

    fn kept(&self) -> MutexGuard<'_, Everything> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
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

    fn is_over(&self, owner: &Owner) -> bool {
        matches!(owner, Owner::Person(key) if self.destroyed.contains(key))
    }
}

impl<C: Clock> Store for MemoryStore<C> {
    fn read(&self, stream: &StreamName, after: Known) -> Result<Vec<Event>, StoreFailure> {
        let kept = self.kept();
        let events = kept.streams.get(stream).map(|stream| &stream.events);
        let events = events.into_iter().flatten().map(|(_, event)| event);
        let next = events.filter(|event| Known::UpTo(event.number) > after);
        Ok(next.cloned().collect())
    }

    fn append(&self, batch: &Batch) -> Result<Appended, StoreFailure> {
        is_admitted(batch)?;
        let mut kept = self.kept();
        kept.has_room(batch.room)?;
        if kept.is_over(&batch.owner) {
            return Ok(Appended::KeyDestroyed);
        }
        let stream = kept.streams.entry(batch.stream.clone()).or_default();
        let last = stream.events.last().map(|(_, event)| event.number);
        if last.map_or(Known::Nothing, Known::UpTo) != batch.after {
            return Ok(Appended::EndsElsewhere);
        }
        let mut last = last.map_or(0, EventNumber::get);
        for event in batch.events.items() {
            last = last.saturating_add(1);
            let event = Event {
                number: EventNumber::new(last).map_err(|_| StoreFailure::TooLarge)?,
                at: self.clock.now(),
                replica: self.replica.clone(),
                schema_version: event.schema_version,
                body: Content::Readable(event.body.clone()),
            };
            stream.events.push((batch.owner.clone(), event));
        }
        let last = EventNumber::new(last).map_err(|_| StoreFailure::TooLarge)?;
        Ok(Appended::Written(last))
    }

    fn delete(&self, stream: &StreamName) -> Result<(), StoreFailure> {
        self.kept().streams.remove(stream);
        Ok(())
    }

    fn keep(&self, blob: Blob<'_>) -> Result<Kept, StoreFailure> {
        let mut kept = self.kept();
        kept.has_room(blob.room)?;
        if kept.is_over(blob.owner) {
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

    fn destroy(&self, key: &PersonalKey) -> Result<(), StoreFailure> {
        let mut kept = self.kept();
        let mut destroyed = BTreeSet::from([key.clone()]);
        for stream in kept.streams.values_mut() {
            for (owner, event) in &mut stream.events {
                if let Some(own) = closed_by(owner, key) {
                    event.body = Content::Destroyed;
                    destroyed.insert(own.clone());
                }
            }
            for (owner, content) in stream.blobs.values_mut() {
                if let Some(own) = closed_by(owner, key) {
                    *content = Content::Destroyed;
                    destroyed.insert(own.clone());
                }
            }
        }
        destroyed.retain(|key| key.thing.is_some());
        kept.destroyed.append(&mut destroyed);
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
            let thing = key.thing.as_ref().map_or("", |thing| thing.as_str());
            format!("{}/{thing}", key.person.as_str())
        }
    };
    Hash::of_bytes(&[owner.as_bytes(), b"\n", blob.content].concat())
}

/// The key of this owner, if destroying the other one takes it: it is the same, or that of the person closes it.
fn closed_by<'a>(owner: &'a Owner, key: &PersonalKey) -> Option<&'a PersonalKey> {
    match owner {
        Owner::Nobody | Owner::Company => None,
        Owner::Person(own) => {
            let is_taken = own == key || (own.person == key.person && key.thing.is_none());
            is_taken.then_some(own)
        }
    }
}
