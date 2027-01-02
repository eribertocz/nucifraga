//! The documents that Nucifraga publishes and stores: their types, their canonical form and their hash.
//!
//! What comes from outside is read once, by [`Shape::read`], and from then on its type says what it is (ENG-1.14).
//! Nothing here prints what it holds (ENG-1.13).

mod base64url;
mod canonical;
mod code;
mod fields;
mod hash;
mod json;
mod list;
mod object;
mod read;
mod record;
mod refusal;
mod shape;
mod text;
mod whole;
mod word;

pub mod form;
pub mod types;

pub use code::Code;
pub use hash::{Contract, hash};
pub use json::Json;
pub use list::{DistinctList, List};
pub use object::Object;
pub use record::Carried;
pub use refusal::Refusal;
pub use shape::Shape;
pub use text::{Hash, Identifier, Text, UtcInstant};
pub use whole::{Integer, Whole};
pub use word::Word;

#[cfg(test)]
mod tests;
