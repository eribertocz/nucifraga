//! The only place that calls the library of encryption (TEC-2): AES-256-GCM with a random nonce (FMT-5.1), and random bytes.

use std::fmt;

use aws_lc_rs::aead::{AES_256_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, UnboundKey};
use aws_lc_rs::error::Unspecified;
use aws_lc_rs::rand;
use nucifraga_contracts::Hash;
use nucifraga_ports::{NoRandomness, Randomness, StoreFailure};
use zeroize::Zeroizing;

const BYTES_OF_KEY: usize = 32;
const DIGITS_OF_KEY: usize = 64;

/// A key. It is erased when it is dropped, and never moves, so it leaves no copy behind.
pub(crate) struct Key(Box<Zeroizing<[u8; BYTES_OF_KEY]>>);

impl Key {
    /// A new one.
    ///
    /// # Errors
    ///
    /// The system gives no random bytes.
    pub(crate) fn new(randomness: &dyn Randomness) -> Result<Self, NoRandomness> {
        let mut key = Self::empty();
        randomness.fill(&mut key.0[..])?;
        Ok(key)
    }

    /// Nothing, if they are not as many as a key has.
    pub(crate) fn of_bytes(bytes: &[u8]) -> Option<Self> {
        let mut key = Self::empty();
        let is_whole = bytes.len() == BYTES_OF_KEY;
        is_whole.then(|| {
            key.0.copy_from_slice(bytes);
            key
        })
    }

    pub(crate) fn bytes(&self) -> &[u8] {
        &self.0[..]
    }

    fn empty() -> Self {
        Self(Box::new(Zeroizing::new([0; BYTES_OF_KEY])))
    }

    /// The nonce, the encrypted text and the tag. The associated data has to be the same to open it.
    ///
    /// # Errors
    ///
    /// There are no random bytes, or the library refuses it.
    pub(crate) fn close(
        &self,
        randomness: &dyn Randomness,
        plain: &[u8],
        associated: &[u8],
    ) -> Result<Vec<u8>, StoreFailure> {
        let mut nonce = [0; NONCE_LEN];
        let filled = randomness.fill(&mut nonce);
        filled.map_err(|_| StoreFailure::Unavailable)?;
        let mut text = Zeroizing::new(plain.to_vec());
        let key = self.for_the_library();
        let tag = key.and_then(|key| {
            let nonce = Nonce::assume_unique_for_key(nonce);
            key.seal_in_place_separate_tag(nonce, Aad::from(associated), &mut text)
        });
        let tag = tag.map_err(|_| StoreFailure::Unavailable)?;
        Ok([&nonce, text.as_slice(), tag.as_ref()].concat())
    }

    /// What `close` closed. Nothing, if it was with another key or another associated data, or if a byte changed.
    pub(crate) fn open(&self, closed: &[u8], associated: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
        let (nonce, text) = closed.split_first_chunk()?;
        let mut plain = Zeroizing::new(text.to_vec());
        let nonce = Nonce::assume_unique_for_key(*nonce);
        let key = self.for_the_library().ok()?;
        let opened = key.open_in_place(nonce, Aad::from(associated), &mut plain);
        let length = opened.ok()?.len();
        plain.truncate(length);
        Some(plain)
    }

    fn for_the_library(&self) -> Result<LessSafeKey, Unspecified> {
        UnboundKey::new(&AES_256_GCM, self.bytes()).map(LessSafeKey::new)
    }
}

/// The key that opens all the others. It is in a file outside the storage, and is never printed (THR-4.7).
pub struct InstallationKey(pub(crate) Key);

impl InstallationKey {
    /// A new one.
    ///
    /// # Errors
    ///
    /// The system gives no random bytes.
    pub fn new(randomness: &dyn Randomness) -> Result<Self, NoRandomness> {
        Key::new(randomness).map(Self)
    }

    /// That of a file with its 64 hexadecimal digits on one line (FMT-5.5). Nothing, if it holds anything else.
    pub fn of_file(content: &[u8]) -> Option<Self> {
        let line = content.strip_suffix(b"\n").unwrap_or(content);
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        if line.len() != DIGITS_OF_KEY {
            return None;
        }
        let mut key = Key::empty();
        for (byte, digits) in key.0.iter_mut().zip(line.chunks(2)) {
            for digit in digits {
                let value = char::from(*digit).to_digit(16)?;
                *byte = (*byte << 4) | u8::try_from(value).ok()?;
            }
        }
        Some(Self(key))
    }

    /// The content of its file.
    pub(crate) fn file(&self) -> Zeroizing<Vec<u8>> {
        // With all its room from the beginning, it never moves.
        let mut content = Zeroizing::new(Vec::with_capacity(DIGITS_OF_KEY.saturating_add(1)));
        for byte in self.0.bytes() {
            for value in [byte >> 4, byte & 0xf] {
                let first = if value < 10 { b'0' } else { b'a' - 10 };
                content.push(first.saturating_add(value));
            }
        }
        content.push(b'\n');
        content
    }

    pub(crate) fn hash(&self) -> Hash {
        Hash::of_bytes(self.0.bytes())
    }
}

impl fmt::Debug for InstallationKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("an installation key")
    }
}

/// The random bytes of the operating system.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemRandomness;

impl Randomness for SystemRandomness {
    fn fill(&self, bytes: &mut [u8]) -> Result<(), NoRandomness> {
        rand::fill(bytes).map_err(|_| NoRandomness)
    }
}
