//! Whether a document has the form of its contract. The schemas are those that are published, inside the program.

mod patterns;

pub(crate) use patterns::{is_month, is_number, is_uuid};

use serde_json::{Map, Value};

/// The words of a schema that explain it and ask for nothing.
const NOTES: [&str; 3] = ["$schema", "title", "description"];

/// The contracts that the record has.
pub(crate) struct Schemas {
    pub(crate) stored_event: Value,
    pub(crate) seal: Value,
    pub(crate) audit_start: Value,
    pub(crate) audit_record: Value,
    pub(crate) heads: Value,
    pub(crate) heads_index: Value,
    pub(crate) outside_seal: Value,
}

macro_rules! schema {
    ($name:literal) => {
        serde_json::from_str(include_str!(concat!(
            "../../contracts/schemas/nucifraga.",
            $name,
            "-1.schema.json"
        )))?
    };
}

impl Schemas {
    /// It fails only if the program was built with a schema that is not JSON.
    pub(crate) fn read() -> Result<Self, serde_json::Error> {
        Ok(Self {
            stored_event: schema!("stored_event"),
            seal: schema!("seal"),
            audit_start: schema!("audit_start"),
            audit_record: schema!("audit_record"),
            heads: schema!("heads"),
            heads_index: schema!("heads_index"),
            outside_seal: schema!("outside_seal"),
        })
    }
}

/// Whether the schema admits the value. What asks for something that is not known here admits nothing, so a schema that
/// changes is never taken as fulfilled.
pub(crate) fn admits(schema: &Value, value: &Value) -> bool {
    let Some(words) = schema.as_object() else {
        return schema == &Value::Bool(true);
    };
    words
        .iter()
        .all(|(word, asked)| NOTES.contains(&word.as_str()) || fulfils(words, word, asked, value))
}

/// Whether the value fulfils one word of its schema. As in JSON Schema, a word about another type asks for nothing.
fn fulfils(words: &Map<String, Value>, word: &str, asked: &Value, value: &Value) -> bool {
    match word {
        "type" => is_of_type(asked, value),
        "const" => value == asked,
        "enum" => asked.as_array().is_some_and(|list| list.contains(value)),
        "oneOf" => asked
            .as_array()
            .is_some_and(|list| list.iter().filter(|one| admits(one, value)).count() == 1),
        "not" => !admits(asked, value),
        "minimum" => value
            .as_i64()
            .is_none_or(|value| asked.as_i64().is_some_and(|least| value >= least)),
        "maximum" => value
            .as_i64()
            .is_none_or(|value| asked.as_i64().is_some_and(|most| value <= most)),
        "pattern" | "minLength" | "maxLength" => value
            .as_str()
            .is_none_or(|text| fulfils_as_text(word, asked, text)),
        "items" | "minItems" | "maxItems" => value
            .as_array()
            .is_none_or(|list| fulfils_as_list(word, asked, list)),
        "required" | "properties" | "additionalProperties" => value
            .as_object()
            .is_none_or(|members| fulfils_as_object(words, word, asked, members)),
        _ => false,
    }
}

fn is_of_type(asked: &Value, value: &Value) -> bool {
    match asked.as_str() {
        Some("object") => value.is_object(),
        Some("array") => value.is_array(),
        Some("string") => value.is_string(),
        Some("integer") => value.is_i64(),
        Some("null") => value.is_null(),
        _ => false,
    }
}

fn fulfils_as_text(word: &str, asked: &Value, text: &str) -> bool {
    match word {
        "pattern" => asked
            .as_str()
            .is_some_and(|pattern| patterns::fits(pattern, text)),
        "minLength" => is_at_most(asked, text.chars().count()),
        _ => is_at_least(asked, text.chars().count()),
    }
}

fn fulfils_as_list(word: &str, asked: &Value, list: &[Value]) -> bool {
    match word {
        "items" => list.iter().all(|one| admits(asked, one)),
        "minItems" => is_at_most(asked, list.len()),
        _ => is_at_least(asked, list.len()),
    }
}

fn fulfils_as_object(
    words: &Map<String, Value>,
    word: &str,
    asked: &Value,
    members: &Map<String, Value>,
) -> bool {
    match word {
        "required" => asked.as_array().is_some_and(|names| {
            let mut names = names.iter().map(Value::as_str);
            names.all(|name| name.is_some_and(|name| members.contains_key(name)))
        }),
        "properties" => asked.as_object().is_some_and(|known| {
            let mut known = known.iter();
            known.all(|(name, schema)| members.get(name).is_none_or(|one| admits(schema, one)))
        }),
        _ => {
            let known = words.get("properties").and_then(Value::as_object);
            let is_known = |name: &String| known.is_some_and(|known| known.contains_key(name));
            asked == &Value::Bool(false) && members.keys().all(is_known)
        }
    }
}

fn is_at_most(asked: &Value, length: usize) -> bool {
    limit(asked).is_some_and(|least| least <= length)
}

fn is_at_least(asked: &Value, length: usize) -> bool {
    limit(asked).is_some_and(|most| most >= length)
}

fn limit(asked: &Value) -> Option<usize> {
    usize::try_from(asked.as_u64()?).ok()
}
