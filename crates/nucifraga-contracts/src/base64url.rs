//! Binary values in base64url without filling (FMT-1.4): RFC 4648, section 5.

use crate::form::Base64url;
use crate::{Refusal, Text};

const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
/// Where each of the four digits of three bytes begins, in bits.
const PLACES: [u32; 4] = [18, 12, 6, 0];

impl<const LEAST: usize, const MOST: usize> Text<Base64url, LEAST, MOST> {
    /// # Errors
    ///
    /// There are no bytes, or their text is shorter or longer than its limits.
    pub fn of_bytes(bytes: &[u8]) -> Result<Self, Refusal> {
        Self::as_it_came(encode(bytes))
    }

    /// Its bytes. Nothing, if these bytes are written in another way: they have only one text.
    pub fn bytes(&self) -> Option<Vec<u8>> {
        let bytes = decode(self.as_str())?;
        (encode(&bytes) == self.as_str()).then_some(bytes)
    }
}

fn encode(bytes: &[u8]) -> String {
    let mut text = String::new();
    for three in bytes.chunks(3) {
        let byte = |at: usize| three.get(at).copied().unwrap_or(0);
        let bits = u32::from_be_bytes([0, byte(0), byte(1), byte(2)]);
        let digits = PLACES.iter().filter_map(|place| {
            let digit = usize::try_from((bits >> place) & 63).ok()?;
            DIGITS.get(digit).map(|digit| char::from(*digit))
        });
        text.extend(digits.take(three.len().saturating_add(1)));
    }
    text
}

/// The bytes, also of a text that is not exactly how they are written.
fn decode(text: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    for four in text.as_bytes().chunks(4) {
        let mut bits = 0;
        for (digit, place) in four.iter().zip(PLACES) {
            let value = DIGITS.iter().position(|one| one == digit)?;
            bits |= u32::try_from(value).ok()? << place;
        }
        let [_, three @ ..] = bits.to_be_bytes();
        bytes.extend(three.iter().take(four.len().saturating_sub(1)));
    }
    Some(bytes)
}
