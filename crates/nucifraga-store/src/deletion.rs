//! How a stream is deleted, so that nobody ever sees half of it (FMT-3.4).

use std::io;

use nucifraga_ports::{Room, StoreFailure, StreamName};

use crate::Directory;
use crate::directory::{State, unavailable};
use crate::layout::{self, GONE};

impl Directory {
    /// Deletes a stream whole, with its blobs. From when it begins, the stream does not exist for anybody.
    ///
    /// # Errors
    ///
    /// The storage cannot be written. The deletion may have begun: the next one who writes in the stream, or the next
    /// start, goes on with it.
    pub fn delete(&self, stream: &StreamName) -> Result<(), StoreFailure> {
        let mut state = self.state();
        state.ends.remove(stream);
        let [events, blobs] = [layout::stream(stream), layout::blobs(stream)];
        let has = |folder: &str| self.files.has(folder).map_err(unavailable);
        if !has(&events)? && !has(&blobs)? {
            return Ok(());
        }
        let marked = state.reserve.write(&self.files, Room::LastActs, || {
            self.files.settle(&events)?;
            self.files.place(&events, GONE, b"")
        });
        marked.map_err(unavailable)?;
        self.delete_what_it_held(stream).map_err(unavailable)
    }

    /// Goes on with a deletion that was cut, if there is one.
    ///
    /// # Errors
    ///
    /// The storage cannot be written.
    pub(crate) fn end_deletion(
        &self,
        state: &State,
        stream: &StreamName,
    ) -> Result<(), StoreFailure> {
        if state.ends.contains_key(stream) || !self.is_gone(stream).map_err(unavailable)? {
            return Ok(());
        }
        self.delete_what_it_held(stream).map_err(unavailable)
    }

    pub(crate) fn is_gone(&self, stream: &StreamName) -> io::Result<bool> {
        self.files
            .has(&format!("{}/{GONE}", layout::stream(stream)))
    }

    /// The mark is on disk before anything goes, also if a process that was killed left it without flushing, and goes only
    /// when no name of the rest is left there.
    fn delete_what_it_held(&self, stream: &StreamName) -> io::Result<()> {
        let [events, blobs] = [layout::stream(stream), layout::blobs(stream)];
        self.files.settle(&events)?;
        self.remove(&blobs, self.files.names(&blobs)?)?;
        self.files.remove_folder(&blobs)?;
        let mut batches = self.files.names(&events)?;
        batches.retain(|name| name != GONE);
        self.remove(&events, batches)?;
        self.files.disk.flush_folder(&self.files.at(&events))?;
        self.remove(&events, vec![GONE.to_owned()])?;
        self.files.remove_folder(&events)
    }

    fn remove(&self, folder: &str, names: Vec<String>) -> io::Result<()> {
        let mut paths = names.iter().map(|name| format!("{folder}/{name}"));
        paths.try_for_each(|path| self.files.disk.remove(&self.files.at(&path)))
    }
}
