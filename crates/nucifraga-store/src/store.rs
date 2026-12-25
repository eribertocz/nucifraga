//! The port `Store` over the directory. Looking at the key, closing and writing are one act under one lock, so nothing is
//! written with a key that was destroyed meanwhile.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use nucifraga_contracts::Hash;
use nucifraga_contracts::types::stored_event_1::{StoredEvent, StoredEventBody};
use nucifraga_ports::{
    Appended, Batch, Blob, Content, Event, Kept, Known, PersonalKey, Store, StoreFailure,
    StoredPath, StreamName,
};

use crate::Directory;
use crate::batch::{self, Signature};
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

    fn append(&self, batch: &Batch) -> Result<Appended, StoreFailure> {
        let mut state = self.state();
        let (stream, need) = (&batch.stream, batch.room.into());
        let Some(key) = self.key_in_use(&mut state, &batch.owner)? else {
            return Ok(Appended::KeyDestroyed);
        };
        let end = self.end_to_write(&mut state, stream)?;
        if end.last != batch.after {
            return Ok(Appended::EndsElsewhere);
        }
        let key = self.key_to_write(&mut state, key, need)?;
        let signature = Signature {
            at: self.clock.now(),
            replica: self.replica.clone(),
        };
        let randomness = &*self.files.randomness;
        let close =
            |number, body: &_| close_event(randomness, key.as_ref(), (stream, number), body);
        let (object, new_end) = batch::write(stream.kind, &end, &batch.events, &signature, close)?;
        self.append_stored(&mut state, stream, need, (&end, &object, new_end))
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
        self.end_to_write(&mut state, blob.stream)?;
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
