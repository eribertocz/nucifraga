//! What Nucifraga keeps, in a directory of the computer: streams of events and blobs, as they are stored. What it confirms
//! is on disk, and what was cut halfway is never taken as good.

mod batch;
mod begin;
mod conversion;
mod deletion;
mod directory;
mod disk;
mod files;
mod layout;
mod lock;
mod open;
mod reading;
mod refusal;
mod room;
mod streams;
mod summed;

pub use batch::ClosedEvent;
pub use conversion::{Conversion, convert};
pub use directory::Directory;
pub use disk::{Created, Disk, SystemDisk, Thing};
pub use open::{OpenFailure, Opened, Outside, Settings};
pub use room::ReserveSize;

#[cfg(test)]
mod tests;
