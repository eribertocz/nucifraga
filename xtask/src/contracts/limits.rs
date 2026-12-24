//! Every text and every list has a maximum (CON-1.5).

use serde_json::Value;

use super::Schema;
use crate::finding::Finding;

pub(super) fn check(schema: &Schema) -> Vec<Finding> {
    let mut places = Vec::new();
    find(&schema.content, "", &mut places);
    let finding = |place| {
        Finding::new(
            "CON-1.5",
            &schema.path,
            format!("`{place}` is a text or a list without a maximum"),
        )
    };
    places.into_iter().map(finding).collect()
}

fn find(value: &Value, at: &str, places: &mut Vec<String>) {
    match value {
        Value::Object(entries) => {
            let has = |word: &str| entries.contains_key(word);
            let endless_text =
                is_of(value, "string") && !(has("maxLength") || has("enum") || has("const"));
            let endless_list = is_of(value, "array") && !has("maxItems");
            if endless_text || endless_list {
                places.push(at.to_owned());
            }
            for (key, inner) in entries {
                find(inner, &format!("{at}/{key}"), places);
            }
        }
        Value::Array(items) => {
            for (number, item) in items.iter().enumerate() {
                find(item, &format!("{at}/{number}"), places);
            }
        }
        _ => {}
    }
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
        ] {
            assert_one(&check(bad), &["CON-1.5", "a-1.schema.json", place]);
        }
    }
}
