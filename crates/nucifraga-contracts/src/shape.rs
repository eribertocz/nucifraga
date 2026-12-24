//! What a type of a contract does: it is read from a document and written in one.

use crate::{Json, Refusal};

/// A type that says all that its schema says, so a value of it always passes its schema.
pub trait Shape: Sized {
    /// # Errors
    ///
    /// The schema refuses the value.
    fn from_json(json: Json) -> Result<Self, Refusal>;

    /// The document that says the same.
    fn to_json(&self) -> Json;

    /// Reads a document from outside.
    ///
    /// # Errors
    ///
    /// The bytes are not JSON as FMT-1 admits it, or the schema refuses them.
    fn read(bytes: &[u8]) -> Result<Self, Refusal> {
        Self::from_json(Json::read(bytes)?)
    }
}

/// `null`, or a value: what a schema writes as `oneOf`.
impl<T: Shape> Shape for Option<T> {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        match json {
            Json::Null => Ok(None),
            json => match T::from_json(json) {
                Ok(value) => Ok(Some(value)),
                Err(_) => Err(Refusal::here("oneOf")),
            },
        }
    }

    fn to_json(&self) -> Json {
        self.as_ref().map_or(Json::Null, Shape::to_json)
    }
}
