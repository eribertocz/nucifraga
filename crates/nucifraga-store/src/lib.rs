//! What Nucifraga keeps, in a directory of the computer: streams of events and blobs, as they are stored. What it confirms
//! is on disk, and what was cut halfway is never taken as good.

mod batch;
mod conversion;
mod deletion;
mod directory;
mod disk;
mod files;
mod layout;
mod lock;
mod open;
mod reading;
mod room;
mod summed;

pub use batch::ClosedEvent;
pub use conversion::{Conversion, convert};
pub use directory::Directory;
pub use disk::{Created, Disk, SystemDisk};
pub use open::{OpenFailure, Outside, Settings};

#[cfg(test)]
mod tests;
