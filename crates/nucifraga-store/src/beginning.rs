//! Where what is kept of a stream begins: with its first event or, in a chain of `audit` that lost its beginning, after the
//! last event that its checkpoint names (FMT-4.4). A checkpoint only says where to begin reading: that nothing more is
//! missing is proved by the seals.

use nucifraga_contracts::types::audit_checkpoint_1::AuditCheckpoint;
use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::types::stored_event_1::StoredEvent;
use nucifraga_contracts::{Hash, Identifier, Shape, Text, hash};
use nucifraga_ports::{Begun, EventNumber, Known, StoreFailure, StreamName};

use crate::Directory;
use crate::begin;
use crate::directory::State;
use crate::files::{Files, STORAGE};
use crate::layout::{self, INSTALLATION, damaged};
use crate::reading::{self, Unread, path_of, wrong};
use crate::refusal::{at, refused};
use crate::room::Need;
use crate::summed::{content, summed};

/// The most that the object of a checkpoint has: several times what its contract admits.
const BYTES_OF_CHECKPOINT: usize = 4_096;

/// The batches of a stream from where it begins.
pub(crate) struct Batches {
    /// The number of the first event of each one, in their order.
    pub(crate) from: Vec<EventNumber>,
    /// The last event before the first one that is read. Nothing, if that is the first one of the stream.
    pub(crate) begins_after: Option<EventNumber>,
}

impl Batches {
    /// Those that a stream has. If it does not begin with its first event, a checkpoint has to say it.
    ///
    /// # Errors
    ///
    /// The disk refuses it, or its beginning is missing.
    pub(crate) fn of(files: &Files, stream: &StreamName) -> Result<Self, Unread> {
        let folder = layout::stream(stream);
        let names = files.names(&folder).map_err(refused(&folder))?;
        let numbers = |number: fn(&str) -> Option<EventNumber>| {
            let mut numbers: Vec<_> = names.iter().filter_map(|name| number(name)).collect();
            numbers.sort_unstable();
            numbers
        };
        let mut from = numbers(layout::number_of_batch);
        // Those of other streams say something else, and one of `mandate` would be false (STO-1.7).
        let checkpoints = if stream.kind == StreamKind::Audit {
            numbers(layout::number_of_checkpoint)
        } else {
            Vec::new()
        };
        for last in checkpoints.into_iter().rev() {
            if let Some(holder) = holder_of_next(files, stream, &from, last)? {
                return Ok(Self {
                    from: from.split_off(holder),
                    begins_after: Some(last),
                });
            }
        }
        match from.first() {
            Some(first) if first.get() != 1 => {
                let first = EventNumber::new(1).unwrap_or(*first);
                Err(wrong(&path_of(stream, first)))
            }
            _ => Ok(Self {
                from,
                begins_after: None,
            }),
        }
    }

    /// The number of the first event that is read.
    pub(crate) fn first(&self) -> Option<EventNumber> {
        match self.begins_after {
            Some(last) => following(last),
            None => self.from.first().copied(),
        }
    }

    /// Sees that the first event that is read, if it is one of these, follows the one that the checkpoint names.
    ///
    /// # Errors
    ///
    /// The checkpoint is damaged or is of something else, or the disk refuses it.
    pub(crate) fn check(
        &self,
        files: &Files,
        stream: &StreamName,
        events: &[StoredEvent],
    ) -> Result<(), Unread> {
        let Some(last) = self.begins_after else {
            return Ok(());
        };
        let first = following(last);
        let Some(first) = events.iter().find(|event| Some(event.n) == first) else {
            return Ok(());
        };
        let (folder, name) = (layout::stream(stream), layout::checkpoint(last));
        let path = layout::inside(&folder, &name);
        let object = files.read(&folder, &name, BYTES_OF_CHECKPOINT);
        let object = object.map_err(refused(&path))?;
        let checkpoint = object.and_then(|object| read(&object));
        let agrees = checkpoint.is_some_and(|checkpoint| {
            checkpoint.replica == stream.id
                && checkpoint.n == last
                && checkpoint.hash == first.previous
        });
        if agrees { Ok(()) } else { Err(wrong(&path)) }
    }
}

fn following(number: EventNumber) -> Option<EventNumber> {
    EventNumber::new(number.get().saturating_add(1)).ok()
}

/// Which of these batches has the event that follows this one, by its place. Nothing, if it is not there.
fn holder_of_next(
    files: &Files,
    stream: &StreamName,
    batches: &[EventNumber],
    last: EventNumber,
) -> Result<Option<usize>, Unread> {
    let Some(next) = following(last) else {
        return Ok(None);
    };
    let before = batches.partition_point(|from| *from <= next);
    let Some((holder, from)) = before.checked_sub(1).zip(batches.get(..before)) else {
        return Ok(None);
    };
    let Some(from) = from.last() else {
        return Ok(None);
    };
    // One that another follows reaches up to it. Of the last one, only itself says where it ends.
    let is_there = *from == next
        || before < batches.len()
        || reading::batch(files, stream, *from, None)?.end.last >= Known::UpTo(next);
    Ok(is_there.then_some(holder))
}

/// What the object of a checkpoint says. Nothing, if it is damaged.
fn read(object: &[u8]) -> Option<AuditCheckpoint> {
    let content = content(object)?;
    let checkpoint = AuditCheckpoint::read(content).ok()?;
    (checkpoint.to_json().canonical() == content).then_some(checkpoint)
}

impl Directory {
    /// Leaves said on disk that a chain begins after this event.
    ///
    /// # Errors
    ///
    /// The storage cannot be written, or the chain is damaged.
    pub(crate) fn leave_checkpoint(
        &self,
        state: &mut State,
        replica: &Identifier,
        last: EventNumber,
    ) -> Result<Begun, StoreFailure> {
        let stream = &StreamName::audit(replica);
        let end = self.look(state, stream)?;
        if end.is_none_or(|end| end.last <= Known::UpTo(last)) {
            return Ok(Begun::NothingFollows);
        }
        if self.first_stored(state, stream)? > Some(last) {
            return Ok(Begun::Said);
        }
        let hash = self.hash_of(state, stream, last)?;
        let checkpoint = AuditCheckpoint {
            at: self.clock.now(),
            contract_version: Text::ours("1.0.0").map_err(|_| StoreFailure::Unavailable)?,
            hash,
            installation: self.installation()?,
            n: last,
            replica: replica.clone(),
        };
        let object = summed(&checkpoint.to_json().canonical());
        // If it fails it may be seen and not be on disk: whoever looks next flushes it.
        state.streams.forget(stream);
        let (folder, name) = (layout::stream(stream), layout::checkpoint(last));
        self.write(state, Need::Upkeep, &folder, || {
            self.files.replace(&folder, &name, &object)
        })?;
        Ok(Begun::Said)
    }

    /// The hash of an event that is there.
    fn hash_of(
        &self,
        state: &mut State,
        stream: &StreamName,
        number: EventNumber,
    ) -> Result<Hash, StoreFailure> {
        let before = EventNumber::new(number.get().saturating_sub(1));
        let before = before.map_or(Known::Nothing, Known::UpTo);
        let events = self.read_stored(state, stream, before)?;
        let event = events.first().filter(|event| event.n == number);
        event
            .map(hash)
            .ok_or_else(|| damaged(&layout::stream(stream)))
    }

    fn installation(&self) -> Result<begin::InstallationId, StoreFailure> {
        let object = self.files.read(STORAGE, INSTALLATION, BYTES_OF_CHECKPOINT);
        let object = object.map_err(refused(INSTALLATION))?;
        let identifier = object.and_then(|object| begin::identifier(&object));
        identifier.ok_or_else(|| damaged(INSTALLATION))
    }

    /// Deletes the batches before where a chain begins and, once they are gone, the checkpoints of before.
    ///
    /// # Errors
    ///
    /// The storage cannot be written, or the chain is damaged.
    pub(crate) fn delete_before_checkpoint(
        &self,
        state: &mut State,
        stream: &StreamName,
    ) -> Result<(), StoreFailure> {
        if self.look(state, stream)?.is_none() {
            return Ok(());
        }
        let batches = Batches::of(&self.files, stream);
        let batches = batches.map_err(|unread| state.streams.unread(stream, unread))?;
        let Some((first, last)) = batches.from.first().zip(batches.begins_after) else {
            return Ok(());
        };
        let folder = layout::stream(stream);
        let flush = || {
            let flushed = self.files.disk.flush_folder(&self.files.at(&folder));
            flushed.map_err(at(&folder))
        };
        self.upkeep(state, || {
            self.remove(&folder, |name| {
                layout::number_of_batch(name).is_some_and(|from| from < *first)
            })?;
            flush()?;
            self.remove(&folder, |name| {
                layout::number_of_checkpoint(name).is_some_and(|other| other < last)
            })?;
            flush()
        })
    }
}
