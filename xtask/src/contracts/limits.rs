//! Every text and every list has a maximum (CON-1.5).

use serde_json::Value;

use super::Schema;
use crate::finding::Finding;

pub(super) fn check(schema: &Schema) -> Vec<Finding> {
    let mut found = Vec::new();
    find(&schema.content, "", &mut found);
    let finding =
        |(place, reason)| Finding::new("CON-1.5", &schema.path, format!("`{place}` {reason}"));
    found.into_iter().map(finding).collect()
}

/// What says which values are admitted. Without any of them, a text of any length is.
const KINDS: [&str; 4] = ["type", "const", "enum", "oneOf"];

type Found = Vec<(String, &'static str)>;

fn find(value: &Value, at: &str, found: &mut Found) {
    match value {
        Value::Object(entries) => {
            if is_endless(value) {
                found.push((at.to_owned(), "is a text or a list without a maximum"));
            }
            for (key, inner) in entries {
                let place = format!("{at}/{key}");
                match (key.as_str(), inner) {
                    ("properties", Value::Object(properties)) => {
                        for (name, property) in properties {
                            admitted(property, &format!("{place}/{name}"), found);
                        }
                    }
                    ("items", _) => admitted(inner, &place, found),
                    ("oneOf", Value::Array(sides)) => {
                        for (number, side) in sides.iter().enumerate() {
                            admitted(side, &format!("{place}/{number}"), found);
                        }
                    }
                    _ => find(inner, &place, found),
                }
            }
        }
        Value::Array(items) => {
            for (number, item) in items.iter().enumerate() {
                find(item, &format!("{at}/{number}"), found);
            }
        }
        _ => {}
    }
}

/// The schema of a value that a document may have.
fn admitted(schema: &Value, at: &str, found: &mut Found) {
    if KINDS.iter().any(|kind| schema.get(kind).is_some()) {
        find(schema, at, found);
    } else {
        found.push((
            at.to_owned(),
            "does not say what it is, so it admits a text without a maximum",
        ));
    }
}

fn is_endless(schema: &Value) -> bool {
    let has = |word: &str| schema.get(word).is_some();
    let text = is_of(schema, "string") && !(has("maxLength") || has("enum") || has("const"));
    text || (is_of(schema, "array") && !has("maxItems"))
}

/// `type` is one word or a list of them.
fn is_of(schema: &Value, word: &str) -> bool {
    match schema.get("type") {
        Some(Value::Array(words)) => words.iter().any(|one| one == word),
        Some(one) => one == word,
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::super::check_contracts;
    use super::super::listed::tests::contract;
    use crate::tests::invented::assert_one;

    #[test]
    fn con_1_5_a_text_or_a_list_without_a_maximum_is_refused() {
        let check = |property: &str| {
            let schema = format!("{{\"properties\": {{\"one\": {property}}}}}");
            check_contracts(&contract(&schema).repository).unwrap()
        };
        for good in [
            r#"{"type": "string", "maxLength": 9}"#,
            r#"{"type": "string", "enum": ["a"]}"#,
            r#"{"type": "string", "const": "a"}"#,
            r#"{"type": "array", "maxItems": 9, "items": {"type": "integer"}}"#,
        ] {
            assert!(check(good).is_empty(), "{good}");
        }
        for (bad, place) in [
            (r#"{"type": "string"}"#, "`/properties/one`"),
            (r#"{"type": ["string", "null"]}"#, "`/properties/one`"),
            (r#"{"type": "array"}"#, "`/properties/one`"),
            (
                r#"{"type": "array", "maxItems": 9, "items": {"type": "string"}}"#,
                "`/properties/one/items`",
            ),
            (
                r#"{"oneOf": [{"type": "null"}, {"type": "string"}]}"#,
                "`/properties/one/oneOf/1`",
            ),
            ("{}", "`/properties/one`"),
            ("true", "`/properties/one`"),
            (r#"{"pattern": "^a+$"}"#, "`/properties/one`"),
            (
                r#"{"type": "array", "maxItems": 9, "items": {}}"#,
                "`/properties/one/items`",
            ),
            (
                r#"{"oneOf": [{"type": "null"}, {}]}"#,
                "`/properties/one/oneOf/1`",
            ),
        ] {
            assert_one(&check(bad), &["CON-1.5", "a-1.schema.json", place]);
        }
    }
}
