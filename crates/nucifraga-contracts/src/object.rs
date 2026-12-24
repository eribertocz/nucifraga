//! The objects of JSON.

use std::cmp::Ordering;

use crate::Json;

/// Of an object whose form its contract leaves open. With what goes around it, it is always read again (FMT-1.5).
const LEVELS_OF_AN_OPEN_PART: usize = 64;

/// Names with their values. No name is repeated (FMT-1.5), and they are always in the order of the canonical form.
#[derive(Clone, Default, Eq, PartialEq)]
pub struct Object(Vec<(String, Json)>);

impl Object {
    /// Nothing, if a name is repeated.
    pub fn new(members: Vec<(String, Json)>) -> Option<Self> {
        let object = Self::of_schema(members);
        let mut neighbors = object.0.iter().zip(object.0.iter().skip(1));
        let repeated = neighbors.any(|((one, _), (other, _))| one == other);
        (!repeated).then_some(object)
    }

    /// The members that a schema gives, which never repeats a name.
    pub(crate) fn of_schema(mut members: Vec<(String, Json)>) -> Self {
        members.sort_unstable_by(|(one, _), (other, _)| order(one, other));
        Self(members)
    }

    /// The value with this name.
    pub fn get(&self, name: &str) -> Option<&Json> {
        let at = self.place(name)?;
        self.0.get(at).map(|(_, value)| value)
    }

    /// The names with their values, in the order of the canonical form.
    pub fn members(&self) -> impl Iterator<Item = (&str, &Json)> {
        self.0.iter().map(|(name, value)| (name.as_str(), value))
    }

    /// Whether it has more levels than a part that a contract leaves open.
    pub(crate) fn is_too_deep(&self) -> bool {
        self.levels() > LEVELS_OF_AN_OPEN_PART
    }

    /// Takes out the value with this name.
    pub(crate) fn take(&mut self, name: &str) -> Option<Json> {
        let at = self.place(name)?;
        Some(self.0.remove(at).1)
    }

    fn place(&self, name: &str) -> Option<usize> {
        self.0
            .binary_search_by(|(other, _)| order(other, name))
            .ok()
    }
}

/// RFC 8785 orders the names by their units of UTF-16, which is not the order of their bytes in UTF-8.
fn order(one: &str, other: &str) -> Ordering {
    one.encode_utf16().cmp(other.encode_utf16())
}
