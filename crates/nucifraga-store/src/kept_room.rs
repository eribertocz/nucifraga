//! How much room what there was before a restore takes (STO-4.10).

use std::io;

use nucifraga_ports::StoreFailure;

use crate::Directory;
use crate::disk::Thing;
use crate::files::Files;
use crate::half_done::is_kept;
use crate::layout::REPLACED;
use crate::refusal::refused;

impl Directory {
    /// How many bytes the state of before a restore has, if it is kept.
    ///
    /// # Errors
    ///
    /// The disk refuses to say it.
    pub fn kept(&self) -> Result<Option<u64>, StoreFailure> {
        kept_room(&self.files).map_err(refused(REPLACED))
    }
}

/// The same, of a storage that is not open.
///
/// # Errors
///
/// The disk refuses to say it.
pub(crate) fn kept_room(files: &Files) -> io::Result<Option<u64>> {
    if !is_kept(files)? {
        return Ok(None);
    }
    let mut size: u64 = 0;
    let mut places = vec![files.at(REPLACED)];
    while let Some(place) = places.pop() {
        match files.disk.look(&place)? {
            Thing::Folder => {
                let names = files.disk.names(&place)?.into_iter();
                places.extend(names.map(|name| place.join(name)));
            }
            Thing::File { length, .. } => size = size.saturating_add(length),
            Thing::Strange => {}
        }
    }
    Ok(Some(size))
}
