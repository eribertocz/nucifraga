//! Hashes, and the signatures over them (FMT-2).

use std::fmt;

use aws_lc_rs::digest::{SHA256, digest};
use aws_lc_rs::signature::{ED25519, UnparsedPublicKey};
use serde_json::Value;

use crate::{base64url, canonical};

/// A SHA-256. It is shown in 64 digits.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct Hash([u8; 32]);

impl Hash {
    pub(crate) fn of_bytes(bytes: &[u8]) -> Self {
        let mut hash = [0; 32];
        // The digest has as many bytes as there is place for.
        for (place, byte) in hash.iter_mut().zip(digest(&SHA256, bytes).as_ref()) {
            *place = *byte;
        }
        Self(hash)
    }

    /// Of 64 digits in lower case, and of nothing else.
    pub(crate) fn of_digits(digits: &str) -> Option<Self> {
        let mut hash = [0; 32];
        let (pairs, left) = digits.as_bytes().as_chunks::<2>();
        if pairs.len() != hash.len() || !left.is_empty() {
            return None;
        }
        for (place, [high, low]) in hash.iter_mut().zip(pairs) {
            *place = digit(*high)?.checked_mul(16)?.checked_add(digit(*low)?)?;
        }
        Some(Self(hash))
    }

    /// That of a document: its name, its major version and its canonical form, without its signatures (FMT-2.1).
    /// Nothing, if it does not say which contract it is.
    pub(crate) fn of_document(document: &Value) -> Option<Self> {
        let name = document.get("contract")?.as_str()?;
        let (major, _) = document
            .get("contract_version")?
            .as_str()?
            .split_once('.')?;
        let mut bytes = [name.as_bytes(), &[0], major.as_bytes(), &[0]].concat();
        let mut signed = document.clone();
        signed.as_object_mut()?.remove("signatures");
        bytes.extend(canonical::write(&signed));
        Some(Self::of_bytes(&bytes))
    }

    /// Whether this is the signature of this hash by this public key, both as they are written (FMT-2.6).
    pub(crate) fn is_signed(&self, key: &str, signature: &str) -> bool {
        let (Some(key), Some(signature)) = (base64url::read(key), base64url::read(signature))
        else {
            return false;
        };
        UnparsedPublicKey::new(&ED25519, key)
            .verify(&self.0, &signature)
            .is_ok()
    }
}

impl fmt::Display for Hash {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0
            .iter()
            .try_for_each(|byte| write!(formatter, "{byte:02x}"))
    }
}

fn digit(character: u8) -> Option<u8> {
    match character {
        b'0'..=b'9' => character.checked_sub(b'0'),
        b'a'..=b'f' => character.checked_sub(b'a')?.checked_add(10),
        _ => None,
    }
}

/// The `kid` of an Ed25519 key, from its public part as it is written: its thumbprint of RFC 7638 (FMT-2.2).
pub(crate) fn kid(key: &str) -> String {
    let document = format!(r#"{{"crv":"Ed25519","kty":"OKP","x":"{key}"}}"#);
    base64url::write(&Hash::of_bytes(document.as_bytes()).0)
}
