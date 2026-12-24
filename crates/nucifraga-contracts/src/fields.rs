//! The members of a closed object, while it is read and while it is written (CON-1.1).

use crate::{Json, Object, Refusal, Shape};

/// Those that are still to be read.
pub(crate) struct Fields(Object);

impl Fields {
    pub(crate) fn of(json: Json) -> Result<Self, Refusal> {
        match json {
            Json::Object(object) => Ok(Self(object)),
            _ => Err(Refusal::here("type")),
        }
    }

    pub(crate) fn required<T: Shape>(&mut self, name: &str) -> Result<T, Refusal> {
        let value = self.optional(name)?;
        value.ok_or_else(|| Refusal::here("required"))
    }

    pub(crate) fn optional<T: Shape>(&mut self, name: &str) -> Result<Option<T>, Refusal> {
        let value = self.0.take(name).map(T::from_json).transpose();
        value.map_err(|refusal| refusal.inside(name))
    }

    /// A member that always says the same.
    pub(crate) fn constant(&mut self, name: &str, text: &str) -> Result<(), Refusal> {
        match self.0.take(name) {
            None => Err(Refusal::here("required")),
            Some(Json::Text(found)) if found == text => Ok(()),
            Some(_) => Err(Refusal::here("const").inside(name)),
        }
    }

    /// Nothing else may be there.
    pub(crate) fn end(self) -> Result<(), Refusal> {
        match self.0.members().next() {
            None => Ok(()),
            Some(_) => Err(Refusal::here("additionalProperties")),
        }
    }
}

/// Those that are already written.
#[derive(Default)]
pub(crate) struct Members(Vec<(String, Json)>);

impl Members {
    /// A member that is optional may not be there.
    pub(crate) fn add<T: Shape>(&mut self, name: &str, value: Option<&T>) {
        let value = value.map(|value| (name.to_owned(), value.to_json()));
        self.0.extend(value);
    }

    pub(crate) fn constant(&mut self, name: &str, text: &str) {
        self.0.push((name.to_owned(), Json::Text(text.to_owned())));
    }

    pub(crate) fn json(self) -> Json {
        Json::Object(Object::of_schema(self.0))
    }
}
