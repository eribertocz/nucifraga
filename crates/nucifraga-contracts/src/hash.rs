//! The hash of a document (FMT-2.1).

use aws_lc_rs::digest::{Context, SHA256};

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
    let mut context = Context::new(&SHA256);
    context.update(T::NAME.as_bytes());
    context.update(&[0]);
    context.update(T::MAJOR.to_string().as_bytes());
    context.update(&[0]);
    context.update(&json.canonical());
    let digest = context.finish();
    let digits = digest.as_ref().iter().map(|byte| format!("{byte:02x}"));
    Hash::known(digits.collect())
}
