//! Reads one level of a schema, and knows which of its words nobody took.

use serde_json::{Map, Value};

use super::{Field, Form, Presence, Repeats};
use crate::problem::Problem;

pub(super) struct Reader<'a> {
    file: &'a str,
    at: String,
    /// The words that are still to be read.
    words: Map<String, Value>,
}

impl<'a> Reader<'a> {
    pub(super) fn root(file: &'a str, schema: &Value) -> Result<Self, Problem> {
        Self::at(file, String::new(), schema)
    }

    fn at(file: &'a str, at: String, schema: &Value) -> Result<Self, Problem> {
        let words = schema.as_object().cloned();
        let words =
            words.ok_or_else(|| Problem::new(format!("{file}, `{at}`"), "it is not an object"))?;
        Ok(Self { file, at, words })
    }

    fn inner(&self, place: &str, schema: &Value) -> Result<Self, Problem> {
        Self::at(self.file, format!("{}/{place}", self.at), schema)
    }

    pub(super) fn problem(&self, reason: impl std::fmt::Display) -> Problem {
        Problem::new(format!("{}, `{}`", self.file, self.at), reason)
    }

    pub(super) fn text(&mut self, word: &str) -> Result<Option<String>, Problem> {
        match self.words.remove(word) {
            None => Ok(None),
            Some(Value::String(text)) => Ok(Some(text)),
            Some(_) => Err(self.problem(format!("`{word}` is not a text"))),
        }
    }

    fn texts(&mut self, word: &str) -> Result<Option<Vec<String>>, Problem> {
        let Some(list) = self.words.remove(word) else {
            return Ok(None);
        };
        let texts = serde_json::from_value(list);
        texts
            .map(Some)
            .map_err(|_| self.problem(format!("`{word}` is not a list of texts")))
    }

    /// The names of a word that joins names to something. Without it, there are none.
    fn names(&mut self, word: &str) -> Result<Map<String, Value>, Problem> {
        match self.words.remove(word) {
            None => Ok(Map::new()),
            Some(Value::Object(names)) => Ok(names),
            Some(_) => Err(self.problem(format!("`{word}` is not an object"))),
        }
    }

    fn number<T: TryFrom<i64>>(&mut self, word: &str) -> Result<Option<T>, Problem> {
        let Some(value) = self.words.remove(word) else {
            return Ok(None);
        };
        let number = value.as_i64().and_then(|number| T::try_from(number).ok());
        number
            .map(Some)
            .ok_or_else(|| self.problem(format!("`{word}` is not a whole number")))
    }

    fn limit<T: TryFrom<i64>>(&mut self, word: &str) -> Result<T, Problem> {
        let limit = self.number(word)?;
        limit.ok_or_else(|| self.problem(format!("it has no `{word}`")))
    }

    /// What this level says, whole. It fails if a word is left.
    pub(super) fn form(&mut self) -> Result<Form, Problem> {
        let form = self.known_form()?;
        match self.words.keys().next() {
            None => Ok(form),
            Some(word) => Err(self.problem(format!("the types do not know how to say `{word}`"))),
        }
    }

    fn known_form(&mut self) -> Result<Form, Problem> {
        if let Some(constant) = self.text("const")? {
            return Ok(Form::Constant(constant));
        }
        if let Some(words) = self.texts("enum")? {
            return Ok(Form::Words(words));
        }
        if let Some(sides) = self.words.remove("oneOf") {
            return self.one_of(&sides);
        }
        match self.text("type")?.as_deref() {
            Some("string") => Ok(Form::Text {
                pattern: self.text("pattern")?,
                least: self.number("minLength")?.unwrap_or(0),
                most: self.limit("maxLength")?,
            }),
            Some("integer") => Ok(Form::Number {
                least: self.limit("minimum")?,
                most: self.limit("maximum")?,
            }),
            Some("array") => self.list(),
            Some("object") => self.object(),
            _ => Err(self.problem("the types do not know its `type`")),
        }
    }

    fn list(&mut self) -> Result<Form, Problem> {
        let items = self.words.remove("items").unwrap_or_default();
        let repeats = match self.words.remove("uniqueItems") {
            Some(Value::Bool(true)) => Repeats::Refused,
            None => Repeats::Admitted,
            Some(_) => return Err(self.problem("`uniqueItems` is `true`, or is not there")),
        };
        Ok(Form::List {
            item: Box::new(self.inner("items", &items)?.form()?),
            least: self.number("minItems")?.unwrap_or(0),
            most: self.limit("maxItems")?,
            repeats,
        })
    }

    fn one_of(&mut self, sides: &Value) -> Result<Form, Problem> {
        let sides = sides.as_array().map(Vec::as_slice).unwrap_or_default();
        let [first, second] = sides else {
            return Err(self.problem("`oneOf` has two sides"));
        };
        let second = self.side("oneOf/1", second)?;
        if *first == serde_json::json!({"type": "null"}) {
            return Ok(Form::Nullable(Box::new(second)));
        }
        let first = self.side("oneOf/0", first)?;
        Ok(Form::Either(Box::new([first, second])))
    }

    /// If a side had two of its own, a value could be in more than one, and the types would admit it.
    fn side(&self, place: &str, schema: &Value) -> Result<Form, Problem> {
        match self.inner(place, schema)?.form()? {
            Form::Nullable(_) | Form::Either(_) => Err(self.problem("`oneOf` inside `oneOf`")),
            form => Ok(form),
        }
    }

    fn object(&mut self) -> Result<Form, Problem> {
        if let Some(not) = self.words.remove("not") {
            let mut not = self.inner("not", &not)?;
            let names = not.texts("required")?;
            return match names {
                Some(names) if not.words.is_empty() => Ok(Form::Open(names)),
                _ => Err(not.problem("it says only `required`")),
            };
        }
        if self.words.remove("additionalProperties") != Some(Value::Bool(false)) {
            return Err(self.problem("it is not closed: an unknown field is an error (CON-1.1)"));
        }
        let required = self.texts("required")?.unwrap_or_default();
        let mut fields = self.fields(&required)?;
        self.put_together(&mut fields)?;
        Ok(Form::Object(fields))
    }

    fn fields(&mut self, required: &[String]) -> Result<Vec<Field>, Problem> {
        let properties = self.names("properties")?;
        if let Some(name) = required.iter().find(|name| !properties.contains_key(*name)) {
            return Err(self.problem(format!("it requires `{name}` and does not say what it is")));
        }
        let mut fields = Vec::new();
        for (name, schema) in properties {
            let mut inner = self.inner(&format!("properties/{name}"), &schema)?;
            let presence = if required.contains(&name) {
                Presence::Required
            } else {
                Presence::Optional
            };
            fields.push(Field {
                about: inner.text("description")?,
                form: inner.form()?,
                presence,
                with: Vec::new(),
                name,
            });
        }
        fields.sort_by(|one, other| one.name.cmp(&other.name));
        Ok(fields)
    }

    /// `dependentRequired`: a field that asks for another goes with it, so that the type cannot have it alone.
    fn put_together(&mut self, fields: &mut Vec<Field>) -> Result<(), Problem> {
        for (name, needs) in self.names("dependentRequired")? {
            let field = take_optional(fields, &name);
            let need = match needs.as_array().map(Vec::as_slice) {
                Some([Value::String(need)]) => fields.iter_mut().find(|one| one.name == *need),
                _ => None,
            };
            match (field, need) {
                (Some(field), Some(need)) if need.presence == Presence::Optional => {
                    need.with.push(field);
                }
                _ => {
                    let reason = "`dependentRequired` joins one optional field to another";
                    return Err(self.problem(reason));
                }
            }
        }
        Ok(())
    }
}

fn take_optional(fields: &mut Vec<Field>, name: &str) -> Option<Field> {
    let is_it = |field: &Field| field.name == name && field.presence == Presence::Optional;
    let at = fields
        .iter()
        .position(|field| is_it(field) && field.with.is_empty())?;
    Some(fields.remove(at))
}
