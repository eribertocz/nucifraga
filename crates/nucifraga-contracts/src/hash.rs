//! The hash of a document (FMT-2.1).

use aws_lc_rs::digest::{SHA256, digest};

use crate::{Hash, Json, Shape};

/// A document that says its contract, and so has an identity.
pub trait Contract: Shape {
    /// The name of the contract, as `nucifraga.error`.
    const NAME: &'static str;
    /// Its major version.
    const MAJOR: u64;
}

/// The identity of a document: its contract, its major version and all that it says, without its signatures.
pub fn hash<T: Contract>(document: &T) -> Hash {
    let mut json = document.to_json();
    if let Json::Object(members) = &mut json {
        members.take("signatures");
    }
    let major = T::MAJOR.to_string();
    let canonical = json.canonical();
    let parts = [T::NAME.as_bytes(), &[0], major.as_bytes(), &[0], &canonical];
    Hash::of_bytes(&parts.concat())
}

impl Hash {
    /// The SHA-256 of these bytes, which is not that of a document: this one names files and blobs.
    pub fn of_bytes(bytes: &[u8]) -> Self {
        let digest = digest(&SHA256, bytes);
        let digits = digest.as_ref().iter().map(|byte| format!("{byte:02x}"));
        Self::known(digits.collect())
    }
}
