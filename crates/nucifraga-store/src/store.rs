//! The port `Store` over the directory. Looking at the key, closing and writing are one act under one lock, so nothing is
//! written with a key that was destroyed meanwhile.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::types::stored_event_1::{StoredEvent, StoredEventBody};
use nucifraga_contracts::{Hash, Identifier, hash};
use nucifraga_ports::{
    Appended, Batch, Begun, Blob, Content, Event, EventNumber, Kept, Known, PersonalKey, Store,
    StoreFailure, StoredPath, StreamName, Written,
};

use crate::Directory;
use crate::batch::{self, End, Signature};
use crate::closed::{close_blob, close_event, open_blob, open_event, parts_of_blob};
use crate::directory::State;
use crate::keys::DataKey;
use crate::layout::{self, KeyPath, damaged};

/// The keys of what is read in one call, each one opened once.
type Opened = BTreeMap<KeyPath, Content<DataKey>>;

impl Store for Directory {
    fn read(&self, stream: &StreamName, after: Known) -> Result<Vec<Event>, StoreFailure> {
        let mut state = self.state();
        let stored = self.read_stored(&mut state, stream, after)?;
        let mut keys = Opened::new();
        let events = stored.into_iter();
        let events = events.map(|event| self.open_stored(&mut state, stream, event, &mut keys));
        events.collect()
    }

    fn first(&self, stream: &StreamName) -> Result<Option<EventNumber>, StoreFailure> {
        self.first_stored(&mut self.state(), stream)
    }

    fn streams(&self, kind: StreamKind) -> Result<Vec<StreamName>, StoreFailure> {
        self.stored_streams(&self.state(), kind)
    }

    fn append(&self, batch: &Batch) -> Result<Appended, StoreFailure> {
        let mut state = self.state();
        let (stream, need) = (&batch.stream, batch.room.into());
        let Some(key) = self.key_in_use(&mut state, &batch.owner)? else {
            return Ok(Appended::KeyDestroyed);
        };
        let end = self.look(&mut state, stream)?;
        if end.as_ref().map_or(Known::Nothing, |end| end.last) != batch.after {
            return Ok(Appended::EndsElsewhere);
        }
        let of_nothing = |hash| End {
            last: Known::Nothing,
            hash,
        };
        let Some(end) = end.or_else(|| batch.previous_of_first().map(of_nothing)) else {
            return Ok(Appended::NotTheStart);
        };
        let key = self.key_to_write(&mut state, key, need)?;
        let signature = Signature {
            at: self.clock.now(),
            replica: self.replica.clone(),
        };
        let randomness = &*self.files.randomness;
        let close =
            |number, body: &_| close_event(randomness, key.as_ref(), (stream, number), body);
        let made = batch::write(stream.kind, &end, &batch.events, &signature, close)?;
        let hashes = made.hashes;
        let written = (&end, &*made.object, made.end);
        let last = self.append_stored(&mut state, stream, need, written)?;
        Ok(last.map_or(Appended::EndsElsewhere, |last| {
            Appended::Written(Written { last, hashes })
        }))
    }

    fn begin_after(&self, replica: &Identifier, last: EventNumber) -> Result<Begun, StoreFailure> {
        self.say_beginning(&mut self.state(), &StreamName::audit(replica), last)
    }

    fn delete_beginning(
        &self,
        replica: &Identifier,
        last: EventNumber,
    ) -> Result<(), StoreFailure> {
        self.delete_up_to(&mut self.state(), &StreamName::audit(replica), last)
    }

    fn delete(&self, stream: &StreamName) -> Result<(), StoreFailure> {
        self.delete_stream(&mut self.state(), stream)
    }

    fn keep(&self, blob: Blob<'_>) -> Result<Kept, StoreFailure> {
        let mut state = self.state();
        let need = blob.room.into();
        let Some(key) = self.key_in_use(&mut state, blob.owner)? else {
            return Ok(Kept::KeyDestroyed);
        };
        // Nobody writes in a stream that is damaged.
        self.look(&mut state, blob.stream)?;
        let key = self.key_to_write(&mut state, key, need)?;
        let stored = close_blob(&*self.files.randomness, key.as_ref(), blob.content)?;
        let name = self.keep_stored(&mut state, blob.stream, need, &stored)?;
        Ok(Kept::As(name))
    }

    fn blob(
        &self,
        stream: &StreamName,
        name: &Hash,
    ) -> Result<Option<Content<Vec<u8>>>, StoreFailure> {
        let mut state = self.state();
        let Some(stored) = self.stored_blob(&mut state, stream, name)? else {
            return Ok(None);
        };
        let wrong = || damaged(&layout::blob(stream, name));
        let (path, content) = parts_of_blob(&stored).ok_or_else(wrong)?;
        let Some(path) = path else {
            return Ok(Some(Content::Readable(content.to_vec())));
        };
        let key = self.key_to_open(&mut state, &path)?;
        opened(&key, |key| open_blob(key, content)).map(Some)
    }

    fn delete_blob(&self, stream: &StreamName, name: &Hash) -> Result<(), StoreFailure> {
        self.delete_stored_blob(&mut self.state(), stream, name)
    }

    fn destroy(&self, key: &PersonalKey) -> Result<(), StoreFailure> {
        self.destroy_keys(&mut self.state(), key)
    }
}

impl Directory {
    fn open_stored(
        &self,
        state: &mut State,
        stream: &StreamName,
        event: StoredEvent,
        keys: &mut Opened,
    ) -> Result<Event, StoreFailure> {
        let hash = hash(&event);
        let body = match event.body {
            StoredEventBody::Clear(body) => Content::Readable(body),
            StoredEventBody::Encrypted(body) => {
                let key = match keys.entry(body.key.clone()) {
                    Entry::Occupied(known) => known.into_mut(),
                    Entry::Vacant(new) => new.insert(self.key_to_open(state, &body.key)?),
                };
                opened(key, |key| open_event(key, (stream, event.n), &body))?
            }
        };
        Ok(Event {
            number: event.n,
            hash,
            at: event.at,
            replica: event.replica,
            schema_version: event.schema_version,
            body,
        })
    }
}

/// What a key closed. If this one does not open it, it is not the one that closed it: that one is what is missing.
fn opened<T>(
    key: &Content<DataKey>,
    open: impl Fn(&DataKey) -> Option<T>,
) -> Result<Content<T>, StoreFailure> {
    let key = match key {
        Content::Readable(key) => key,
        Content::Destroyed => return Ok(Content::Destroyed),
        Content::Damaged(path) => return Ok(Content::Damaged(path.clone())),
    };
    match open(key) {
        Some(content) => Ok(Content::Readable(content)),
        None => StoredPath::ours(key.path.as_str())
            .map(Content::Damaged)
            .map_err(|_| StoreFailure::Unavailable),
    }
}
