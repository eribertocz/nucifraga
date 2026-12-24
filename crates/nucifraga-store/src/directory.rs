//! Streams and blobs in a directory, as they are stored: whoever calls has already closed them with their key.

use std::collections::BTreeMap;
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
use crate::room::Reserve;

/// Of how many streams it remembers where they end. Beyond it, it forgets them all and reads them again.
const ENDS_REMEMBERED: usize = 10_000;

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
    /// Where the streams end that were already looked at, of which everything is on disk.
    pub(crate) ends: BTreeMap<StreamName, End>,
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
        match self.end(&mut state, stream)? {
            Some(end) if end.last > after => reading::events(&self.files, stream, after),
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
        self.end_deletion(&state, stream)?;
        let known = self.end(&mut state, stream)?;
        let end = known.map_or_else(|| End::of_nothing(stream), Ok);
        let end = end.map_err(|_| StoreFailure::Unavailable)?;
        if end.last != after {
            return Ok(Appended::EndsElsewhere);
        }
        let signature = Signature {
            at: self.clock.now(),
            replica: self.replica.clone(),
        };
        let (object, new_end) = batch::write(stream.kind, &end, events, &signature)?;
        // If this fails, what is on disk is not known, and the next one looks at it.
        state.ends.remove(stream);
        let folder = layout::stream(stream);
        let name = layout::batch(end.next().map_err(|_| StoreFailure::TooLarge)?);
        let is_new = after == Known::Nothing;
        let placed = self.write(&mut state, room, || {
            if is_new {
                self.files.settle(&folder)?;
            }
            self.files.place(&folder, &name, &object)
        })?;
        let (Placed::New, Known::UpTo(last)) = (placed, new_end.last) else {
            return Ok(Appended::EndsElsewhere);
        };
        state.remember(stream, new_end);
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
        self.end_deletion(&state, stream)?;
        let (folder, name) = (layout::blobs(stream), Hash::of_bytes(stored));
        let placed = self.write(&mut state, room, || {
            self.files.settle(&folder)?;
            self.files.place(&folder, name.as_str(), stored)
        })?;
        // One that was already there may be damaged, and then nothing is confirmed.
        if placed == Placed::Taken {
            reading::blob(&self.files, stream, &name)?;
        }
        Ok(name)
    }

    /// A blob of a stream, as it is stored. Nothing, if that stream has none with this name.
    ///
    /// # Errors
    ///
    /// The storage cannot be read, or the blob is damaged.
    pub fn blob(&self, stream: &StreamName, name: &Hash) -> Result<Option<Vec<u8>>, StoreFailure> {
        let _state = self.state();
        if self.is_gone(stream).map_err(unavailable)? {
            return Ok(None);
        }
        reading::blob(&self.files, stream, name)
    }

    pub(crate) fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Where a stream ends, with all that it has on disk. Nothing, if there is none.
    fn end(&self, state: &mut State, stream: &StreamName) -> Result<Option<End>, StoreFailure> {
        if let Some(end) = state.ends.get(stream) {
            return Ok(Some(end.clone()));
        }
        let folder = layout::stream(stream);
        let exists = self.files.has(&folder).map_err(unavailable)?;
        if !exists || self.is_gone(stream).map_err(unavailable)? {
            return Ok(None);
        }
        self.files.settle(&folder).map_err(unavailable)?;
        let end = reading::end(&self.files, stream)?;
        if let Some(end) = &end {
            state.remember(stream, end.clone());
        }
        Ok(end)
    }

    fn write<T>(
        &self,
        state: &mut State,
        room: Room,
        write: impl Fn() -> io::Result<T>,
    ) -> Result<T, StoreFailure> {
        let written = state.reserve.write(&self.files, room, write);
        written.map_err(unavailable)
    }
}

impl State {
    fn remember(&mut self, stream: &StreamName, end: End) {
        if self.ends.len() >= ENDS_REMEMBERED {
            self.ends.clear();
        }
        self.ends.insert(stream.clone(), end);
    }
}

/// The port says only that the disk does not answer.
pub(crate) fn unavailable(_: io::Error) -> StoreFailure {
    StoreFailure::Unavailable
}
