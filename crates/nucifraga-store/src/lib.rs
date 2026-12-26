//! What Nucifraga keeps, in a directory of the computer: streams of events and blobs, closed with the key of their owner.
//! What it confirms is on disk, what was cut halfway is never taken as good, and what a key closed is read only with it.

mod at_once;
mod backup;
mod batch;
mod batches;
mod begin;
mod change;
mod cipher;
mod closed;
mod complete;
mod conversion;
mod copy;
mod cut;
mod deletion;
mod directory;
mod disk;
mod files;
mod half_done;
mod index;
mod kept_keys;
mod kept_room;
mod key_files;
mod keyring;
mod keys;
mod layout;
mod lock;
mod network;
mod objects;
mod of_nobody;
mod open;
mod open_failure;
mod orders;
mod reading;
mod refusal;
mod restore;
mod room;
mod shown_path;
mod stopped;
mod store;
mod streams;
mod summed;
mod verify;

pub use backup::back_up;
pub use change::{ChangeFailure, Damage, KeyChange, change_key};
pub use cipher::{InstallationKey, SystemRandomness};
pub use conversion::{Conversion, convert};
pub use directory::{CannotWrite, Directory};
pub use disk::{Created, Disk, SystemDisk, Thing};
pub use files::random_name;
pub use key_files::new_key_files;
pub use network::is_of_the_network;
pub use open::{Opened, Outside, Settings, Taken};
pub use open_failure::OpenFailure;
pub use orders::{
    Accepted, BackupFailure, BackupOrder, Before, Kept, Made, Moment, Place, RestoreFailure,
    RestoreOrder, Restored, Resumed, Undone, Unfit, Unrestored, Verified, VerifyFailure,
};
pub use restore::{keep, restore, undo};
pub use room::ReserveSize;
pub use shown_path::{legible, legible_path, shown_name};
pub use verify::verify;

#[cfg(test)]
mod tests;
