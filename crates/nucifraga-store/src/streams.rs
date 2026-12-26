//! What is remembered of the streams that were already looked at, so as not to read them again.

use std::collections::{BTreeMap, BTreeSet};

use nucifraga_ports::{EventNumber, Known, StoreFailure, StreamName};

use crate::batch::End;
use crate::reading::Unread;

/// Of how many streams it remembers something. Beyond it, it forgets them all and looks at them again.
pub(crate) const REMEMBERED: usize = 10_000;

/// The last batch of a stream.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct LastBatch {
    /// The number of its first event, with which it is named.
    pub(crate) from: EventNumber,
    /// Where the stream ends with it.
    pub(crate) end: End,
}

/// What the disk refused of a stream. Nobody uses the stream until it no longer does. One thing never hides the other.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct Pending {
    /// Reading its events after what was known.
    pub(crate) reading: Option<Known>,
    /// Deleting its files that were never whole.
    pub(crate) tidying: bool,
}

#[derive(Default)]
pub(crate) struct Streams {
    /// Their last batch, or that they have no events. It is on disk.
    ends: BTreeMap<StreamName, Option<LastBatch>>,
    /// Those whose blobs that are seen are on disk.
    with_blobs: BTreeSet<StreamName>,
    /// Those that were read and are wrong, with the path that is. They are never forgotten: nobody writes in one again.
    damaged: BTreeMap<StreamName, StoreFailure>,
    /// Those of which something has to be tried again. They are not forgotten either.
    pending: BTreeMap<StreamName, Pending>,
}

impl Streams {
    /// Where a stream ends, if it is remembered.
    pub(crate) fn end(&self, stream: &StreamName) -> Option<Option<LastBatch>> {
        self.ends.get(stream).cloned()
    }

    pub(crate) fn remember(&mut self, stream: &StreamName, end: Option<LastBatch>) {
        if self.ends.len() >= REMEMBERED {
            self.ends.clear();
        }
        self.ends.insert(stream.clone(), end);
    }

    /// The damage of a stream that was read and is wrong.
    pub(crate) fn damage(&self, stream: &StreamName) -> Option<StoreFailure> {
        self.damaged.get(stream).cloned()
    }

    /// The failure of reading a stream. If it is wrong, it is remembered.
    pub(crate) fn unread(&mut self, stream: &StreamName, unread: Unread) -> StoreFailure {
        match unread {
            Unread::Wrong(failure) => {
                self.damaged.insert(stream.clone(), failure.clone());
                failure
            }
            Unread::Refused(failure) => failure,
        }
    }

    pub(crate) fn pending(&self, stream: &StreamName) -> Option<Pending> {
        self.pending.get(stream).copied()
    }

    /// What there is to try again of it, to add to it.
    pub(crate) fn leave_pending(&mut self, stream: &StreamName) -> &mut Pending {
        self.pending.entry(stream.clone()).or_default()
    }

    pub(crate) fn no_longer_pending(&mut self, stream: &StreamName) {
        self.pending.remove(stream);
    }

    /// Its events are being deleted, so nobody reads them again.
    pub(crate) fn no_longer_reading(&mut self, stream: &StreamName) {
        if let Some(pending) = self.pending.get_mut(stream) {
            pending.reading = None;
        }
    }

    pub(crate) fn has_blobs_on_disk(&self, stream: &StreamName) -> bool {
        self.with_blobs.contains(stream)
    }

    pub(crate) fn remember_blobs(&mut self, stream: &StreamName) {
        if self.with_blobs.len() >= REMEMBERED {
            self.with_blobs.clear();
        }
        self.with_blobs.insert(stream.clone());
    }

    /// A call is going to change its events. If it fails, what it left is not known.
    pub(crate) fn forget(&mut self, stream: &StreamName) {
        self.ends.remove(stream);
    }

    /// The same, of its blobs.
    pub(crate) fn forget_blobs(&mut self, stream: &StreamName) {
        self.with_blobs.remove(stream);
    }

    /// It is going to be deleted, which is how damage is solved. What was pending is tried again and finds nothing.
    pub(crate) fn forget_all(&mut self, stream: &StreamName) {
        self.forget(stream);
        self.forget_blobs(stream);
        self.damaged.remove(stream);
    }
}
