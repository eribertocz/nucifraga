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
use crate::streams::{Seen, Streams};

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
        match self.look(&mut state, stream)? {
            Seen::Ends(end) if end.last > after => reading::events(&self.files, stream, after)
                .map_err(|failure| state.streams.close(stream, failure)),
            _ => Ok(Vec::new()),
        }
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
        state.streams.remember(stream, Seen::Ends(new_end));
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
        if self.look(&mut state, stream)? == Seen::Gone {
            return Ok(None);
        }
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

    /// What there is of a stream. It is on disk: whoever is told of it acts on it.
    ///
    /// # Errors
    ///
    /// The storage cannot be read, or the stream is damaged.
    fn look(&self, state: &mut State, stream: &StreamName) -> Result<Seen, StoreFailure> {
        self.files.is_there().map_err(unavailable)?;
        if let Some(seen) = state.streams.recall(stream)? {
            return Ok(seen);
        }
        let seen = self.look_at_disk(stream)?;
        state.streams.remember(stream, seen.clone());
        Ok(seen)
    }

    fn look_at_disk(&self, stream: &StreamName) -> Result<Seen, StoreFailure> {
        let folder = layout::stream(stream);
        let refused = refused(&self.files, &folder);
        if !self.files.has_folder(&folder).map_err(&refused)? {
            self.files.settle_missing(&folder).map_err(&refused)?;
            return Ok(Seen::Nothing);
        }
        self.files.settle(&folder).map_err(&refused)?;
        if self.is_gone(stream).map_err(&refused)? {
            return Ok(Seen::Gone);
        }
        let end = reading::end(&self.files, stream)?;
        Ok(end.map_or(Seen::Nothing, Seen::Ends))
    }

    /// Where a stream ends for whoever is going to write in it. One that is being deleted is first deleted whole.
    fn end_to_write(&self, state: &mut State, stream: &StreamName) -> Result<End, StoreFailure> {
        match self.look(state, stream)? {
            Seen::Ends(end) => return Ok(end),
            Seen::Nothing => {}
            Seen::Gone => self.end_deletion(state, stream)?,
        }
        End::of_nothing(stream).map_err(|_| StoreFailure::Unavailable)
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
