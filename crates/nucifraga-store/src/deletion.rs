//! How a stream is deleted, so that nobody ever sees half of it (FMT-3.4).

use std::io;

use nucifraga_ports::{StoreFailure, StreamName};

use crate::Directory;
use crate::directory::State;
use crate::files::{Files, found};
use crate::layout::{self, GONE};
use crate::refusal::{not_read, not_written};
use crate::room::Need;

impl Directory {
    /// Deletes a stream whole, with its blobs, also if it is damaged. From when it begins, the stream does not exist for
    /// anybody.
    ///
    /// # Errors
    ///
    /// The storage cannot be written, or the stream holds something that is not of the storage and that cannot be taken
    /// away. The deletion may have begun: the next one who writes in the stream, or the next start, goes on with it.
    pub fn delete(&self, stream: &StreamName) -> Result<(), StoreFailure> {
        let mut state = self.state();
        state.streams.open_again(stream);
        self.delete_all(&mut state, stream)?;
        // The stream is deleted. If the reserve is not made, the next one who needs it says why.
        let now = self.clock.now();
        let completed = state.reserve.complete(&self.files, &now);
        completed.map(drop).or(Ok(()))
    }

    fn delete_all(&self, state: &mut State, stream: &StreamName) -> Result<(), StoreFailure> {
        let [events, blobs] = [layout::stream(stream), layout::blobs(stream)];
        let has = |folder: &str| {
            self.files
                .has_folder(folder)
                .map_err(not_read(&self.files, folder))
        };
        let is_there = [has(&events)?, has(&blobs)?].contains(&true);
        if !is_there {
            return self
                .files
                .settle_missing(&events)
                .map_err(not_written(&events));
        }
        self.write(state, Need::Upkeep, &events, || {
            self.files.settle(&events)?;
            self.files.place(&events, GONE, b"")
        })?;
        self.end_deletion(state, stream)
    }

    /// Goes on with the deletion of a stream that has the mark `gone`. If something in it prevents ending it, it is closed.
    ///
    /// # Errors
    ///
    /// Those of `delete`.
    pub(crate) fn end_deletion(
        &self,
        state: &mut State,
        stream: &StreamName,
    ) -> Result<(), StoreFailure> {
        state.streams.open_again(stream);
        let deleted = self.delete_what_it_held(stream);
        deleted.map_err(|failure| state.streams.close(stream, failure))
    }

    pub(crate) fn is_gone(&self, stream: &StreamName) -> io::Result<bool> {
        let mark = self.files.at(&layout::stream(stream)).join(GONE);
        Ok(found(self.files.disk.look(&mark))?.is_some())
    }

    /// The mark is on disk before anything goes, also if a process that was killed left it without flushing, and goes only
    /// when no name of the rest is left there.
    fn delete_what_it_held(&self, stream: &StreamName) -> Result<(), StoreFailure> {
        let [events, blobs] = [layout::stream(stream), layout::blobs(stream)];
        let of_events = not_written(&events);
        self.files.settle(&events).map_err(&of_events)?;
        remove(&self.files, &blobs, |_| true)?;
        self.files
            .remove_folder(&blobs)
            .map_err(not_written(&blobs))?;
        remove(&self.files, &events, |name| name != GONE)?;
        let folder = self.files.at(&events);
        self.files.disk.flush_folder(&folder).map_err(&of_events)?;
        remove(&self.files, &events, |_| true)?;
        self.files.remove_folder(&events).map_err(&of_events)
    }
}

/// Takes away the files of a folder whose name is one of these.
///
/// # Errors
///
/// The disk refuses it. If it is because one is not a file or may not be taken away, it is damaged.
pub(crate) fn remove(
    files: &Files,
    folder: &str,
    is_one: impl Fn(&str) -> bool,
) -> Result<(), StoreFailure> {
    let names = files.names(folder).map_err(not_written(folder))?;
    for name in names.iter().filter(|name| is_one(name)) {
        let path = if folder.is_empty() {
            name.clone()
        } else {
            format!("{folder}/{name}")
        };
        files
            .disk
            .remove(&files.at(&path))
            .map_err(not_written(&path))?;
    }
    Ok(())
}
