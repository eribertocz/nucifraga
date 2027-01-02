//! What the product asks of the outside (ARC-2.2). Here are only the interfaces: an adapter fulfils each one, and what
//! uses them receives it.

mod clock;
mod randomness;
mod store;

#[cfg(any(test, feature = "doubles"))]
pub mod doubles;

pub use clock::Clock;
pub use randomness::{NoRandomness, Randomness};
pub use store::{
    Appended, Batch, Begun, Blob, Content, Event, EventNumber, Kept, Known, NewEvent, Owner,
    PersonalKey, Room, Store, StoreFailure, StoredPath, StreamName, Written,
};

#[cfg(test)]
mod tests;
