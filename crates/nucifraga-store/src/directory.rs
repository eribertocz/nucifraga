//! Streams and blobs in a directory, as they are stored: whoever calls has the lock, and has already closed them with their
//! key.

use std::ffi::OsString;
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::types::stored_event_1::StoredEvent;
use nucifraga_contracts::{Hash, Identifier};
use nucifraga_ports::{Clock, EventNumber, Known, StoreFailure, StreamName};

use crate::batch::End;
use crate::beginning::Batches;
use crate::cipher::InstallationKey;
use crate::deletion::is_gone;
use crate::files::{Files, Placed};
use crate::keyring::Keys;
use crate::layout::{self, GONE, STREAMS};
use crate::lock::Lock;
use crate::reading;
use crate::refusal::{at, is_full, refused, unavailable};
use crate::room::{Need, Reserve};
use crate::streams::{LastBatch, Streams};

/// The storage of one replica, whose it is until it is dropped.
pub struct Directory {
    pub(crate) files: Files,
    pub(crate) clock: Box<dyn Clock>,
    pub(crate) replica: Identifier,
    pub(crate) key: InstallationKey,
    /// One thing is done at a time, so nobody sees a stream while it is deleted or while it is not yet on disk.
    pub(crate) state: Mutex<State>,
    pub(crate) lock: Lock,
    /// Whether the lock was once not in its place. From then on another process may write here.
    pub(crate) was_lost: AtomicBool,
}

pub(crate) struct State {
    pub(crate) reserve: Reserve,
    /// What the start found unfinished in the first level. What is begun from then on is not here.
    pub(crate) unfinished: Vec<OsString>,
    pub(crate) streams: Streams,
    pub(crate) keys: Keys,
}

/// Why the storage cannot be written now.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CannotWrite {
    /// There is no space left.
    Full,
    /// The disk refuses it.
    Refused,
    /// The lock is no longer in its place, so this storage may be of somebody else. It is so until it is opened again.
    LockLost,
}

impl Directory {
    /// Looks at whether the storage can be written now, with a file that it writes, flushes and deletes. It waits for
    /// nobody who reads or writes, and does not use what is kept for the last acts. If the lock was once not in its place,
    /// it cannot until it is opened again (STO-1.9).
    ///
    /// # Errors
    ///
    /// It cannot.
    pub fn try_writing(&self) -> Result<(), CannotWrite> {
        if self.is_lost() {
            return Err(CannotWrite::LockLost);
        }
        self.files.try_writing().map_err(|failure| {
            if is_full(&failure) {
                CannotWrite::Full
            } else {
                CannotWrite::Refused
            }
        })
    }

    /// Whether the lock is not in its place, or once was not.
    pub(crate) fn is_lost(&self) -> bool {
        if self.lock.is_lost(&self.files) {
            self.was_lost.store(true, Ordering::Relaxed);
        }
        self.was_lost.load(Ordering::Relaxed)
    }

    /// The events that follow what is known, as they are stored: at least one if there are more, and none at the end of
    /// the stream.
    ///
    /// # Errors
    ///
    /// The storage cannot be read, or what comes next is damaged.
    pub(crate) fn read_stored(
        &self,
        state: &mut State,
        stream: &StreamName,
        after: Known,
    ) -> Result<Vec<StoredEvent>, StoreFailure> {
        let end = self.look(state, stream)?;
        if end.is_none_or(|end| end.last <= after) {
            return Ok(Vec::new());
        }
        reading::events(&self.files, stream, after).map_err(|unread| {
            // Nobody writes there while this is refused.
            let streams = &mut state.streams;
            streams.leave_pending(stream).reading = Some(after);
            streams.unread(stream, unread)
        })
    }

    /// The number of the first event that is read of a stream.
    ///
    /// # Errors
    ///
    /// The storage cannot be read, or the stream is damaged.
    pub(crate) fn first_stored(
        &self,
        state: &mut State,
        stream: &StreamName,
    ) -> Result<Option<EventNumber>, StoreFailure> {
        if self.look(state, stream)?.is_none() {
            return Ok(None);
        }
        let batches = Batches::of(&self.files, stream);
        let batches = batches.map_err(|unread| state.streams.unread(stream, unread))?;
        Ok(batches.first())
    }

    /// The streams of a kind that have events and are not being deleted, in order. The state is asked for because
    /// nobody writes meanwhile.
    ///
    /// # Errors
    ///
    /// The storage cannot be read.
    pub(crate) fn stored_streams(
        &self,
        _: &State,
        kind: StreamKind,
    ) -> Result<Vec<StreamName>, StoreFailure> {
        let mut streams = reading::streams(&self.files, STREAMS, kind)?;
        // What the disk refuses of one is told to whoever reads it.
        streams.retain(|stream| {
            let names = self.files.names(&layout::stream(stream));
            names.map_or(true, |names| {
                let is_gone = names.iter().any(|name| name == GONE);
                !is_gone
                    && names
                        .iter()
                        .any(|name| layout::number_of_batch(name).is_some())
            })
        });
        self.files.is_there().map_err(unavailable)?;
        streams.sort();
        Ok(streams)
    }

    /// Writes the object of a batch where a stream ends, and gives the number of its last event. Nothing, if the stream
    /// ends elsewhere.
    ///
    /// # Errors
    ///
    /// The storage cannot be written. Nothing was confirmed.
    pub(crate) fn append_stored(
        &self,
        state: &mut State,
        stream: &StreamName,
        need: Need,
        (after, object, end): (&End, &[u8], End),
    ) -> Result<Option<EventNumber>, StoreFailure> {
        state.streams.forget(stream);
        let folder = layout::stream(stream);
        let from = after.next().map_err(|_| StoreFailure::TooLarge)?;
        let name = layout::batch(from);
        let is_new = after.last == Known::Nothing;
        let placed = self.write(state, need, &folder, || {
            if is_new {
                self.files.settle(&folder)?;
            }
            self.files.place(&folder, &name, object)
        })?;
        let (Placed::New, Known::UpTo(last)) = (placed, end.last) else {
            return Ok(None);
        };
        let batch = LastBatch { from, end };
        state.streams.remember(stream, Some(batch));
        Ok(Some(last))
    }

    /// Keeps a blob of a stream, as it is stored, and gives its name. Keeping the same bytes again changes nothing.
    ///
    /// # Errors
    ///
    /// The storage cannot be written.
    pub(crate) fn keep_stored(
        &self,
        state: &mut State,
        stream: &StreamName,
        need: Need,
        stored: &[u8],
    ) -> Result<Hash, StoreFailure> {
        let (folder, name) = (layout::blobs(stream), Hash::of_bytes(stored));
        self.files.has_folder(&folder).map_err(refused(&folder))?;
        state.streams.forget_blobs(stream);
        let placed = self.write(state, need, &folder, || {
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
    pub(crate) fn stored_blob(
        &self,
        state: &mut State,
        stream: &StreamName,
        name: &Hash,
    ) -> Result<Option<Vec<u8>>, StoreFailure> {
        self.look(state, stream)?;
        let folder = layout::blobs(stream);
        let exists = self.files.has_folder(&folder).map_err(refused(&folder))?;
        if exists && !state.streams.has_blobs_on_disk(stream) {
            self.files.settle(&folder).map_err(refused(&folder))?;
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
    pub(crate) fn look(
        &self,
        state: &mut State,
        stream: &StreamName,
    ) -> Result<Option<End>, StoreFailure> {
        self.files.is_there().map_err(unavailable)?;
        if let Some(damage) = state.streams.damage(stream) {
            return Err(damage);
        }
        self.try_again(state, stream)?;
        let batch = if let Some(batch) = state.streams.end(stream) {
            // Whoever wrote after one that is gone would leave a hole.
            if let Some(LastBatch { from, .. }) = &batch {
                let is_there = reading::is_there(&self.files, stream, *from);
                is_there.map_err(|unread| state.streams.unread(stream, unread))?;
            }
            batch
        } else {
            let batch = self.look_at_disk(state, stream)?;
            state.streams.remember(stream, batch.clone());
            batch
        };
        Ok(batch.map(|batch| batch.end))
    }

    /// Does what the disk refused before, if there is something.
    fn try_again(&self, state: &mut State, stream: &StreamName) -> Result<(), StoreFailure> {
        let Some(pending) = state.streams.pending(stream) else {
            return Ok(());
        };
        if pending.tidying {
            self.tidy(state, &layout::stream(stream))?;
        }
        if let Some(after) = pending.reading {
            let read = reading::events(&self.files, stream, after).map(drop);
            read.map_err(|unread| state.streams.unread(stream, unread))?;
        }
        state.streams.no_longer_pending(stream);
        Ok(())
    }

    /// A deletion that began is ended first.
    fn look_at_disk(
        &self,
        state: &mut State,
        stream: &StreamName,
    ) -> Result<Option<LastBatch>, StoreFailure> {
        let folder = layout::stream(stream);
        let refused = refused(&folder);
        if !self.files.has_folder(&folder).map_err(&refused)? {
            self.files.settle_missing(&folder).map_err(&refused)?;
            return Ok(None);
        }
        self.files.settle(&folder).map_err(&refused)?;
        if is_gone(&self.files, stream).map_err(&refused)? {
            return self.end_deletion(state, stream).map(|()| None);
        }
        let end = reading::end(&self.files, stream);
        end.map_err(|unread| state.streams.unread(stream, unread))
    }

    /// Writes what has this path, with the room that this need has.
    pub(crate) fn write<T>(
        &self,
        state: &mut State,
        need: Need,
        path: &str,
        write: impl Fn() -> io::Result<T>,
    ) -> Result<T, StoreFailure> {
        let write = || write().map_err(at(path));
        let written = state
            .reserve
            .write(&self.files, &self.clock.now(), need, write);
        written.map_err(|refused| refused.told())
    }
}
