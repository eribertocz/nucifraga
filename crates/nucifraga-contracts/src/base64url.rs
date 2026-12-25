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

    /// Its bytes.
    pub fn bytes(&self) -> Vec<u8> {
        decode(self.as_str())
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

/// Whether it is how some bytes are written. The last digits may have bits that are of no byte: they are zeros, so that
/// the same bytes have only one text.
pub(crate) fn is_exact(text: &str) -> bool {
    let last = text.bytes().last().map(value);
    let left_over = match text.len() % 4 {
        0 => 0,
        2 => 0b1111,
        3 => 0b11,
        _ => return false,
    };
    last.is_some_and(|last| last & left_over == 0)
}

/// The bytes of a text that has its form.
fn decode(text: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    for four in text.as_bytes().chunks(4) {
        let mut bits = 0;
        for (digit, place) in four.iter().zip(PLACES) {
            bits |= value(*digit) << place;
        }
        let [_, three @ ..] = bits.to_be_bytes();
        bytes.extend(three);
    }
    // The last digits may be of fewer than three bytes. Asking it for every four of them costs more than all the rest.
    bytes.truncate(text.len().saturating_mul(3) / 4);
    bytes
}

/// What a digit is worth. The form admits no other sign.
fn value(digit: u8) -> u32 {
    (0..)
        .zip(DIGITS)
        .find(|(_, one)| **one == digit)
        .map_or(0, |(value, _)| value)
}
