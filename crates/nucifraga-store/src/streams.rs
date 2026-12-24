//! What is remembered of the streams that were already looked at, so as not to read them again.

use std::collections::{BTreeMap, BTreeSet};

use nucifraga_ports::{StoreFailure, StoredPath, StreamName};

use crate::batch::End;

/// Of how many streams it remembers something. Beyond it, it forgets them all and looks at them again.
pub(crate) const REMEMBERED: usize = 10_000;

/// What there is of a stream, and is on disk.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Seen {
    /// It has no events.
    Nothing,
    /// Its events end here.
    Ends(End),
    /// It is being deleted: it does not exist for anybody, and its files are still there.
    Gone,
}

#[derive(Default)]
pub(crate) struct Streams {
    seen: BTreeMap<StreamName, Seen>,
    /// Those whose blobs that are seen are on disk.
    with_blobs: BTreeSet<StreamName>,
    /// Those that are damaged, with the path that is. They are never forgotten, because nobody writes in one again.
    closed: BTreeMap<StreamName, StoredPath>,
}

impl Streams {
    /// What is remembered of a stream.
    ///
    /// # Errors
    ///
    /// It is damaged.
    pub(crate) fn recall(&self, stream: &StreamName) -> Result<Option<Seen>, StoreFailure> {
        match self.closed.get(stream) {
            Some(path) => Err(StoreFailure::Damaged(path.clone())),
            None => Ok(self.seen.get(stream).cloned()),
        }
    }

    pub(crate) fn remember(&mut self, stream: &StreamName, seen: Seen) {
        if self.seen.len() >= REMEMBERED {
            self.seen.clear();
        }
        self.seen.insert(stream.clone(), seen);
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
        self.seen.remove(stream);
    }

    /// The same, of its blobs.
    pub(crate) fn forget_blobs(&mut self, stream: &StreamName) {
        self.with_blobs.remove(stream);
    }

    /// Closes a stream if this failure is that it is damaged, and gives the same failure.
    pub(crate) fn close(&mut self, stream: &StreamName, failure: StoreFailure) -> StoreFailure {
        if let StoreFailure::Damaged(path) = &failure {
            self.closed.insert(stream.clone(), path.clone());
        }
        failure
    }

    /// It is going to be deleted, which is how damage is solved.
    pub(crate) fn open_again(&mut self, stream: &StreamName) {
        self.forget(stream);
        self.forget_blobs(stream);
        self.closed.remove(stream);
    }
}
