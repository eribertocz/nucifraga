//! Doubles of the ports for the tests: they give the same in every run (ENG-1.5).

mod clock;
mod randomness;
mod store;

pub use clock::FixedClock;
pub use randomness::CountedRandomness;
pub use store::MemoryStore;
