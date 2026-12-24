//! Streams and blobs in a directory, as they are stored: whoever calls has already closed them with their key.

use std::io;
use std::sync::{Mutex, MutexGuard, PoisonError};

use nucifraga_contracts::types::stored_event_1::StoredEvent;
use nucifraga_contracts::{Hash, Identifier, List};
use nucifraga_ports::{Appended, Clock, Known, Room, StoreFailure, StreamName};

use crate::batch::{self, ClosedEvent, End, Signature};
use crate::files::{Files, Placed};
use crate::layout;
use crate::lock::Lock;
use crate::reading;
use crate::refusal::{at, refused, unavailable};
use crate::room::{Need, Reserve};
use crate::streams::{Pending, Streams};

/// The storage of one replica, whose it is until it is dropped.
pub struct Directory {
    pub(crate) files: Files,
    pub(crate) clock: Box<dyn Clock>,
    pub(crate) replica: Identifier,
    /// One thing is done at a time, so nobody sees a stream while it is deleted or while it is not yet on disk.
    pub(crate) state: Mutex<State>,
    pub(crate) _lock: Lock,
}

pub(crate) struct State {
    pub(crate) reserve: Reserve,
    pub(crate) streams: Streams,
}

impl Directory {
    /// The events that follow what is known, as they are stored: at least one if there are more, and none at the end of
    /// the stream.
    ///
    /// # Errors
    ///
    /// The storage cannot be read, or what comes next is damaged.
    pub fn read(
        &self,
        stream: &StreamName,
        after: Known,
    ) -> Result<Vec<StoredEvent>, StoreFailure> {
        let mut state = self.state();
        let end = self.look(&mut state, stream)?;
        if end.is_none_or(|end| end.last <= after) {
            return Ok(Vec::new());
        }
        reading::events(&self.files, stream, after).map_err(|unread| {
            // Nobody writes there while this is refused.
            let streams = &mut state.streams;
            streams.leave_pending(stream, Pending::Reading(after));
            streams.unread(stream, unread)
        })
    }

    /// Writes events at the end of a stream. Of two that continue the same event, one is written.
    ///
    /// # Errors
    ///
    /// The storage cannot be written, what it holds is damaged, or this is too large. Nothing was confirmed.
    pub fn append(
        &self,
        stream: &StreamName,
        after: Known,
        room: Room,
        events: &List<ClosedEvent, 1, 500>,
    ) -> Result<Appended, StoreFailure> {
        let mut state = self.state();
        let end = self.end_to_write(&mut state, stream)?;
        if end.last != after {
            return Ok(Appended::EndsElsewhere);
        }
        let signature = Signature {
            at: self.clock.now(),
            replica: self.replica.clone(),
        };
        let (object, new_end) = batch::write(stream.kind, &end, events, &signature)?;
        state.streams.forget(stream);
        let folder = layout::stream(stream);
        let name = layout::batch(end.next().map_err(|_| StoreFailure::TooLarge)?);
        let is_new = after == Known::Nothing;
        let placed = self.write(&mut state, room.into(), &folder, || {
            if is_new {
                self.files.settle(&folder)?;
            }
            self.files.place(&folder, &name, &object)
        })?;
        let (Placed::New, Known::UpTo(last)) = (placed, new_end.last) else {
            return Ok(Appended::EndsElsewhere);
        };
        state.streams.remember(stream, Some(new_end));
        Ok(Appended::Written(last))
    }

    /// Keeps a blob of a stream, as it is stored, and gives its name. Keeping the same bytes again changes nothing.
    ///
    /// # Errors
    ///
    /// The storage cannot be written.
    pub fn keep(
        &self,
        stream: &StreamName,
        room: Room,
        stored: &[u8],
    ) -> Result<Hash, StoreFailure> {
        let mut state = self.state();
        self.end_to_write(&mut state, stream)?;
        let (folder, name) = (layout::blobs(stream), Hash::of_bytes(stored));
        self.files
            .has_folder(&folder)
            .map_err(refused(&self.files, &folder))?;
        state.streams.forget_blobs(stream);
        let placed = self.write(&mut state, room.into(), &folder, || {
            self.files.settle(&folder)?;
            self.files.place(&folder, name.as_str(), stored)
        })?;
        // One that was already there may be damaged, and then nothing is confirmed.
        if placed == Placed::Taken {
            reading::blob(&self.files, stream, &name)?;
        }
        state.streams.remember_blobs(stream);
        Ok(name)
    }

    /// A blob of a stream, as it is stored. Nothing, if that stream has none with this name.
    ///
    /// # Errors
    ///
    /// The storage cannot be read, or the blob is damaged.
    pub fn blob(&self, stream: &StreamName, name: &Hash) -> Result<Option<Vec<u8>>, StoreFailure> {
        let mut state = self.state();
        self.look(&mut state, stream)?;
        let folder = layout::blobs(stream);
        let exists = self
            .files
            .has_folder(&folder)
            .map_err(refused(&self.files, &folder))?;
        if exists && !state.streams.has_blobs_on_disk(stream) {
            self.files
                .settle(&folder)
                .map_err(refused(&self.files, &folder))?;
            state.streams.remember_blobs(stream);
        }
        reading::blob(&self.files, stream, name)
    }

    pub(crate) fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Where a stream ends, if it has events. It is on disk: whoever is told of it acts on it.
    ///
    /// # Errors
    ///
    /// The storage cannot be read, or the stream is damaged, or the disk still refuses something of it.
    fn look(&self, state: &mut State, stream: &StreamName) -> Result<Option<End>, StoreFailure> {
        self.files.is_there().map_err(unavailable)?;
        if let Some(damage) = state.streams.damage(stream) {
            return Err(damage);
        }
        self.try_again(state, stream)?;
        if let Some(end) = state.streams.end(stream) {
            return Ok(end);
        }
        let end = self.look_at_disk(state, stream)?;
        state.streams.remember(stream, end.clone());
        Ok(end)
    }

    /// Does what the disk refused before, if there is something.
    fn try_again(&self, state: &mut State, stream: &StreamName) -> Result<(), StoreFailure> {
        match state.streams.pending(stream) {
            None => return Ok(()),
            Some(Pending::Reading(after)) => {
                let read = reading::events(&self.files, stream, after).map(drop);
                read.map_err(|unread| state.streams.unread(stream, unread))?;
            }
            Some(Pending::Tidying) => self.tidy(state, &layout::stream(stream))?,
        }
        state.streams.no_longer_pending(stream);
        Ok(())
    }

    /// A deletion that began is ended first.
    fn look_at_disk(
        &self,
        state: &mut State,
        stream: &StreamName,
    ) -> Result<Option<End>, StoreFailure> {
        let folder = layout::stream(stream);
        let refused = refused(&self.files, &folder);
        if !self.files.has_folder(&folder).map_err(&refused)? {
            self.files.settle_missing(&folder).map_err(&refused)?;
            return Ok(None);
        }
        self.files.settle(&folder).map_err(&refused)?;
        if self.is_gone(stream).map_err(&refused)? {
            return self.end_deletion(state, stream).map(|()| None);
        }
        let end = reading::end(&self.files, stream);
        end.map_err(|unread| state.streams.unread(stream, unread))
    }

    /// What whoever writes in a stream has to follow.
    fn end_to_write(&self, state: &mut State, stream: &StreamName) -> Result<End, StoreFailure> {
        match self.look(state, stream)? {
            Some(end) => Ok(end),
            None => End::of_nothing(stream).map_err(|_| StoreFailure::Unavailable),
        }
    }

    /// Writes in a folder of a stream, with the room that this need has.
    pub(crate) fn write<T>(
        &self,
        state: &mut State,
        need: Need,
        folder: &str,
        write: impl Fn() -> io::Result<T>,
    ) -> Result<T, StoreFailure> {
        let write = || write().map_err(at(folder));
        let written = state
            .reserve
            .write(&self.files, &self.clock.now(), need, write);
        written.map_err(|refused| refused.told(&self.files))
    }
}
