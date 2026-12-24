//! What Nucifraga keeps, in a directory of the computer (STO-1.4). What it confirms is on disk, and what was cut halfway
//! is never taken as good.

mod disk;
mod place;

pub use disk::{Created, Disk, SystemDisk};
pub use place::{Placed, place, settle};

#[cfg(test)]
mod tests;
