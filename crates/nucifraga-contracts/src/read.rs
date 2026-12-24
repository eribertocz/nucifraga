//! Reads the bytes of a document from outside. `serde_json` reads the signs and the texts; here is what FMT-1.2 and
//! FMT-1.5 refuse besides.

use std::fmt;

use serde::de::{Deserialize, Deserializer, Error, MapAccess, SeqAccess, Visitor};

use crate::{Integer, Json, Object, Refusal};

/// Of lists and objects one inside another, in a whole document (FMT-1.5).
const LEVELS_OF_A_DOCUMENT: usize = 100;

impl Json {
    /// Reads a document whole.
    ///
    /// # Errors
    ///
    /// The bytes are not one JSON in UTF-8, a name is repeated, a number is not whole, exact and written in its only
    /// way, or lists and objects are one inside another more than 100 deep.
    pub fn read(bytes: &[u8]) -> Result<Self, Refusal> {
        match serde_json::from_slice(bytes) {
            Ok(Admitted(json)) if json.levels() <= LEVELS_OF_A_DOCUMENT => Ok(json),
            _ => Err(Refusal::NotJson),
        }
    }
}

/// A value while it is read.
struct Admitted(Json);

impl<'de> Deserialize<'de> for Admitted {
    fn deserialize<D: Deserializer<'de>>(source: D) -> Result<Self, D::Error> {
        source.deserialize_any(Reader).map(Admitted)
    }
}

/// `-0`, `1.0`, `1e3` and a whole number too large for its type all arrive as a number with a point, which it does not
/// take.
struct Reader;

impl<'de> Visitor<'de> for Reader {
    type Value = Json;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a value of FMT-1")
    }

    fn visit_unit<E: Error>(self) -> Result<Json, E> {
        Ok(Json::Null)
    }

    fn visit_bool<E: Error>(self, truth: bool) -> Result<Json, E> {
        Ok(Json::Truth(truth))
    }

    fn visit_i64<E: Error>(self, number: i64) -> Result<Json, E> {
        let number = Integer::new(number).map_err(|_| E::custom("out of range"))?;
        Ok(Json::Number(number))
    }

    fn visit_u64<E: Error>(self, number: u64) -> Result<Json, E> {
        self.visit_i64(i64::try_from(number).map_err(E::custom)?)
    }

    fn visit_str<E: Error>(self, text: &str) -> Result<Json, E> {
        Ok(Json::Text(text.to_owned()))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<Json, A::Error> {
        let mut list = Vec::new();
        while let Some(Admitted(item)) = items.next_element()? {
            list.push(item);
        }
        Ok(Json::List(list))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut entries: A) -> Result<Json, A::Error> {
        let mut members = Vec::new();
        while let Some((name, Admitted(value))) = entries.next_entry()? {
            members.push((name, value));
        }
        let object = Object::new(members).ok_or_else(|| A::Error::custom("a repeated name"))?;
        Ok(Json::Object(object))
    }
}
