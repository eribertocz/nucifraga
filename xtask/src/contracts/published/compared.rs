//! What a schema no longer admits or promises. What it knows to be only more passes; any other difference does not.

use std::collections::BTreeSet;

use serde_json::{Map, Value};

/// What the new schema has less than the old one, with its place.
pub(super) enum Less {
    Removed(String),
    Changed(String),
}

/// What only explains.
const WORDS_OF_TEXT: [&str; 4] = ["$comment", "$schema", "description", "title"];

pub(super) fn compare(before: &Value, after: &Value) -> Vec<Less> {
    let mut less = Vec::new();
    schemas(before, after, "", &mut less);
    less
}

fn schemas(before: &Value, after: &Value, at: &str, less: &mut Vec<Less>) {
    let (Value::Object(old), Value::Object(new)) = (before, after) else {
        if before != after {
            less.push(Less::Changed(at.to_owned()));
        }
        return;
    };
    let words: BTreeSet<&String> = old.keys().chain(new.keys()).collect();
    for word in words {
        let (old, new) = (old.get(word), new.get(word));
        if old == new || WORDS_OF_TEXT.contains(&word.as_str()) {
            continue;
        }
        let place = format!("{at}/{word}");
        match (word.as_str(), old, new) {
            ("properties" | "$defs", old, new) => names(old, new, &place, less),
            ("enum", Some(Value::Array(old)), Some(Value::Array(new))) => {
                let gone = old.iter().filter(|value| !new.contains(value));
                less.extend(gone.map(|value| Less::Removed(format!("{place}/{value}"))));
            }
            ("items", Some(old), Some(new)) => schemas(old, new, &place, less),
            ("oneOf", Some(Value::Array(old)), Some(Value::Array(new)))
                if old.len() == new.len() =>
            {
                for (number, (old, new)) in old.iter().zip(new).enumerate() {
                    schemas(old, new, &format!("{place}/{number}"), less);
                }
            }
            (_, old, new) if admits_more(word, old, new) => {}
            _ => less.push(Less::Changed(place)),
        }
    }
}

/// Names may be added, and those that there were stay.
fn names(before: Option<&Value>, after: Option<&Value>, at: &str, less: &mut Vec<Less>) {
    let none = Map::new();
    let of = |value: Option<&Value>| value.and_then(Value::as_object).unwrap_or(&none).clone();
    let after = of(after);
    for (name, old) in of(before) {
        let place = format!("{at}/{name}");
        match after.get(&name) {
            Some(new) => schemas(&old, new, &place, less),
            None => less.push(Less::Removed(place)),
        }
    }
}

/// A limit that moves away.
fn admits_more(word: &str, before: Option<&Value>, after: Option<&Value>) -> bool {
    let (Some(old), Some(new)) = (
        before.and_then(Value::as_i64),
        after.and_then(Value::as_i64),
    ) else {
        return false;
    };
    match word {
        "maxLength" | "maxItems" | "maximum" => new > old,
        "minLength" | "minItems" | "minimum" => new < old,
        _ => false,
    }
}
