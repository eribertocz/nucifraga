//! Where what is kept of a stream begins: with its first event or, in a chain of `audit` that lost its beginning, with the
//! first one that is there, which follows the one that its checkpoint names (FMT-4.4). A checkpoint proves nothing: that no
//! more is missing is proved by the seals.

use nucifraga_contracts::types::audit_checkpoint_1::AuditCheckpoint;
use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::types::stored_event_1::StoredEvent;
use nucifraga_contracts::{Hash, Shape, Text};
use nucifraga_ports::{Begun, EventNumber, Known, StoreFailure, StreamName};

use crate::Directory;
use crate::batch::End;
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

/// The batches of a stream.
pub(crate) struct Batches {
    /// The number of the first event of each one, in their order.
    pub(crate) from: Vec<EventNumber>,
    /// The event before the first one that is there. Nothing, if that is the first one of the stream.
    begins_after: Option<EventNumber>,
}

impl Batches {
    /// Those that a stream has. If it does not begin with its first event, a checkpoint has to name the one before.
    ///
    /// # Errors
    ///
    /// The disk refuses it, or its beginning is missing.
    pub(crate) fn of(files: &Files, stream: &StreamName) -> Result<Self, Unread> {
        let folder = layout::stream(stream);
        let names = files.names(&folder).map_err(refused(&folder))?;
        let from = names
            .iter()
            .filter_map(|name| layout::number_of_batch(name));
        let from: Vec<EventNumber> = from.collect();
        let begins_after = from.first().and_then(|first| before(*first));
        if let Some(last) = begins_after {
            // Those of other streams say something else, and one of `mandate` would be false (STO-1.7).
            let has_checkpoint =
                stream.kind == StreamKind::Audit && names.contains(&layout::checkpoint(last));
            if !has_checkpoint {
                let first = EventNumber::new(1).unwrap_or(last);
                return Err(wrong(&path_of(stream, first)));
            }
        }
        Ok(Self { from, begins_after })
    }

    /// The number of the first event.
    pub(crate) fn first(&self) -> Option<EventNumber> {
        self.from.first().copied()
    }

    /// Sees that the first event, if it is the first one of these, follows the one that the checkpoint names.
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
        let first = events.first().filter(|event| Some(event.n) == self.first());
        let Some((last, first)) = self.begins_after.zip(first) else {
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

    /// Those that end at this event or before, which the last one of the stream never does. They are followed from the first
    /// one to the one that stays: what is altered in them could not be seen once they are gone.
    ///
    /// # Errors
    ///
    /// The disk refuses one, or one does not follow the one before it.
    fn going(
        &self,
        files: &Files,
        stream: &StreamName,
        last: EventNumber,
    ) -> Result<Vec<Going>, Unread> {
        let others = self.from.iter().skip(1);
        let count = others
            .take_while(|next| before(**next) <= Some(last))
            .count();
        let mut going = Vec::new();
        if count == 0 {
            return Ok(going);
        }
        let mut end: Option<End> = None;
        for from in self.from.iter().take(count.saturating_add(1)) {
            let read = reading::batch(files, stream, *from, end.as_ref())?;
            self.check(files, stream, &read.events)?;
            if let Some(hash) = end.map(|end| end.hash)
                && let Some(last) = before(*from)
            {
                going.push(Going { last, hash });
            }
            end = Some(read.end);
        }
        Ok(going)
    }
}

/// A batch that goes, by the last of its events.
struct Going {
    last: EventNumber,
    hash: Hash,
}

/// The number before this one. Nothing, before the first one.
fn before(number: EventNumber) -> Option<EventNumber> {
    EventNumber::new(number.get().saturating_sub(1)).ok()
}

/// What the object of a checkpoint says. Nothing, if it is damaged.
fn read(object: &[u8]) -> Option<AuditCheckpoint> {
    let content = content(object)?;
    let checkpoint = AuditCheckpoint::read(content).ok()?;
    (checkpoint.to_json().canonical() == content).then_some(checkpoint)
}

impl Directory {
    /// Leaves the checkpoint with which a chain is going to begin after this event, or after the end of the last batch that
    /// goes whole.
    ///
    /// # Errors
    ///
    /// The storage cannot be written, or the chain is damaged.
    pub(crate) fn say_beginning(
        &self,
        state: &mut State,
        stream: &StreamName,
        last: EventNumber,
    ) -> Result<Begun, StoreFailure> {
        let mut going = self.going(state, stream, last)?;
        let Some(batch) = going.pop() else {
            return Ok(Begun::NothingGoes);
        };
        let last = batch.last;
        self.leave_checkpoint(state, stream, batch)?;
        Ok(Begun::After(last))
    }

    /// Deletes the batches that end at this event or before, the oldest first, and then the checkpoints of before. Each one
    /// goes once the checkpoint of its end is on disk: so, wherever it is cut, the first event that is there has its own.
    ///
    /// # Errors
    ///
    /// The storage cannot be written, or the chain is damaged.
    pub(crate) fn delete_up_to(
        &self,
        state: &mut State,
        stream: &StreamName,
        last: EventNumber,
    ) -> Result<(), StoreFailure> {
        for batch in self.going(state, stream, last)? {
            let last = batch.last;
            self.leave_checkpoint(state, stream, batch)?;
            self.take_from_chain(state, stream, &|name| {
                layout::number_of_batch(name).is_some_and(|from| from <= last)
            })?;
        }
        let Some(first) = self.first_stored(state, stream)? else {
            return Ok(());
        };
        self.take_from_chain(state, stream, &|name| {
            layout::number_of_checkpoint(name).is_some_and(|other| Some(other) < before(first))
        })
    }

    /// The batches that go if a chain loses what it has up to this event. None, if nothing follows it.
    fn going(
        &self,
        state: &mut State,
        stream: &StreamName,
        last: EventNumber,
    ) -> Result<Vec<Going>, StoreFailure> {
        let end = self.look(state, stream)?;
        if end.is_none_or(|end| end.last <= Known::UpTo(last)) {
            return Ok(Vec::new());
        }
        let batches = Batches::of(&self.files, stream);
        let going = batches.and_then(|batches| batches.going(&self.files, stream, last));
        going.map_err(|unread| state.streams.unread(stream, unread))
    }

    /// Leaves on disk the checkpoint of the end of a batch.
    fn leave_checkpoint(
        &self,
        state: &mut State,
        stream: &StreamName,
        Going { last, hash }: Going,
    ) -> Result<(), StoreFailure> {
        let checkpoint = AuditCheckpoint {
            at: self.clock.now(),
            contract_version: Text::ours("1.0.0").map_err(|_| StoreFailure::Unavailable)?,
            hash,
            installation: self.installation()?,
            n: last,
            replica: stream.id.clone(),
        };
        let object = summed(&checkpoint.to_json().canonical());
        let (folder, name) = (layout::stream(stream), layout::checkpoint(last));
        self.write(state, Need::Upkeep, &folder, || {
            self.files.replace(&folder, &name, &object)
        })
    }

    /// Takes away the files of a chain with one of these names, and leaves it so on disk.
    fn take_from_chain(
        &self,
        state: &mut State,
        stream: &StreamName,
        is_one: &dyn Fn(&str) -> bool,
    ) -> Result<(), StoreFailure> {
        let folder = layout::stream(stream);
        self.upkeep(state, || {
            self.remove(&folder, is_one)?;
            let flushed = self.files.disk.flush_folder(&self.files.at(&folder));
            flushed.map_err(at(&folder))
        })
    }

    fn installation(&self) -> Result<begin::InstallationId, StoreFailure> {
        let object = self.files.read(STORAGE, INSTALLATION, BYTES_OF_CHECKPOINT);
        let object = object.map_err(refused(INSTALLATION))?;
        let identifier = object.and_then(|object| begin::identifier(&object));
        identifier.ok_or_else(|| damaged(INSTALLATION))
    }
}
