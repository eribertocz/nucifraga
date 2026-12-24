//! Chance that nobody can foresee, for keys and identifiers.

use nucifraga_contracts::Code;

/// Gives random bytes.
pub trait Randomness: Send + Sync {
    /// Fills these bytes.
    ///
    /// # Errors
    ///
    /// The system gives none. The bytes are not to be used.
    fn fill(&self, bytes: &mut [u8]) -> Result<(), NoRandomness>;
}

/// The system gave no random bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NoRandomness;

impl NoRandomness {
    /// The code with which it is told.
    pub fn code(self) -> Code {
        Code::ApiInternal
    }
}
