use std::sync::atomic::{AtomicU64, Ordering};

use crate::{NoRandomness, Randomness};

/// Bytes that are never those of the call before, and always the same in the same order of calls.
#[derive(Debug, Default)]
pub struct CountedRandomness(AtomicU64);

impl Randomness for CountedRandomness {
    fn fill(&self, bytes: &mut [u8]) -> Result<(), NoRandomness> {
        for group in bytes.chunks_mut(8) {
            let number = self.0.fetch_add(1, Ordering::Relaxed);
            for (byte, given) in group.iter_mut().zip(number.to_le_bytes()) {
                *byte = given;
            }
        }
        Ok(())
    }
}
