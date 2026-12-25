//! What Nucifraga keeps, in a directory of the computer: streams of events and blobs, closed with the key of their owner.
//! What it confirms is on disk, what was cut halfway is never taken as good, and what a key closed is read only with it.

mod batch;
mod begin;
mod change;
mod cipher;
mod closed;
mod conversion;
mod deletion;
mod directory;
mod disk;
mod files;
mod key_files;
mod keyring;
mod keys;
mod layout;
mod lock;
mod network;
mod open;
mod reading;
mod refusal;
mod room;
mod store;
mod streams;
mod summed;

pub use change::{ChangeFailure, Damage, KeyChange, change_key};
pub use cipher::{InstallationKey, SystemRandomness};
pub use conversion::{Conversion, convert};
pub use directory::{CannotWrite, Directory};
pub use disk::{Created, Disk, SystemDisk, Thing};
pub use files::random_name;
pub use key_files::new_key_files;
pub use network::is_of_the_network;
pub use open::{OpenFailure, Opened, Outside, Settings, Taken};
pub use room::ReserveSize;

#[cfg(test)]
mod tests;
