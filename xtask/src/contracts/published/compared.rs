//! What a schema no longer admits or promises. What it knows to be only more passes; any other difference does not.

use std::collections::BTreeSet;

use serde_json::Value;

/// What the new schema has less than the old one, with its place.
pub(super) enum Less {
    Removed(String),
    Changed(String),
}

/// What only explains.
const WORDS_OF_TEXT: [&str; 3] = ["$comment", "description", "title"];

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
    // Of an object that is not closed, a new name was already admitted, with any value.
    let is_closed = [old, new]
        .iter()
        .all(|schema| schema.get("additionalProperties") == Some(&Value::Bool(false)));
    let lists = values(before).zip(values(after));
    if let Some((old, new)) = &lists {
        listed(old, new, at, less);
    }
    let words: BTreeSet<&String> = old.keys().chain(new.keys()).collect();
    for word in words {
        if lists.is_some() && matches!(word.as_str(), "const" | "enum") {
            continue;
        }
        let (old, new) = (old.get(word), new.get(word));
        if old == new || WORDS_OF_TEXT.contains(&word.as_str()) {
            continue;
        }
        let place = format!("{at}/{word}");
        match (word.as_str(), old, new) {
            ("$defs", old, new) => names(old, new, Added::More, &place, less),
            ("properties", old, new) => {
                let added = if is_closed { Added::More } else { Added::Less };
                names(old, new, added, &place, less);
            }
            ("items", Some(old), Some(new)) => schemas(old, new, &place, less),
            ("oneOf", Some(Value::Array(old)), Some(Value::Array(new)))
                if old.len() == new.len() =>
            {
                sides(old, new, &place, less);
            }
            (_, old, new) if admits_more(word, old, new) => {}
            _ => less.push(Less::Changed(place)),
        }
    }
}

/// The only values that a schema admits, if it says which.
enum Values<'a> {
    Constant(&'a Value),
    List(&'a [Value]),
}

fn values(schema: &Value) -> Option<Values<'_>> {
    match (schema.get("const"), schema.get("enum")) {
        (Some(value), None) => Some(Values::Constant(value)),
        (None, Some(Value::Array(list))) => Some(Values::List(list)),
        _ => None,
    }
}

/// A constant is a list of one value. More values take nothing away; each one that is no longer there does.
fn listed(before: &Values<'_>, after: &Values<'_>, at: &str, less: &mut Vec<Less>) {
    let stays = |value: &Value| match after {
        Values::Constant(one) => *one == value,
        Values::List(list) => list.contains(value),
    };
    match before {
        Values::Constant(value) if !stays(value) => {
            less.push(Less::Changed(format!("{at}/const")));
        }
        Values::Constant(_) => {}
        Values::List(list) => {
            let gone = list.iter().filter(|value| !stays(value));
            less.extend(gone.map(|value| Less::Removed(format!("{at}/enum/{value}"))));
        }
    }
}

/// What a new name does to the documents that there were.
#[derive(Clone, Copy)]
enum Added {
    More,
    Less,
}

fn names(
    before: Option<&Value>,
    after: Option<&Value>,
    added: Added,
    at: &str,
    less: &mut Vec<Less>,
) {
    let of = |value: Option<&Value>| value.and_then(Value::as_object).cloned();
    let (before, after) = (
        of(before).unwrap_or_default(),
        of(after).unwrap_or_default(),
    );
    for (name, old) in &before {
        let place = format!("{at}/{name}");
        match after.get(name) {
            Some(new) => schemas(old, new, &place, less),
            None => less.push(Less::Removed(place)),
        }
    }
    if let Added::Less = added {
        let new = after.keys().filter(|name| !before.contains_key(*name));
        less.extend(new.map(|name| Less::Changed(format!("{at}/{name}"))));
    }
}

/// A value in two sides is refused, so a side that admits more may take from the whole. Only `null` never meets another.
fn sides(before: &[Value], after: &[Value], at: &str, less: &mut Vec<Less>) {
    let null = serde_json::json!({"type": "null"});
    for (number, (old, new)) in before.iter().zip(after).enumerate() {
        let place = format!("{at}/{number}");
        if before.len() == 2 && before.contains(&null) {
            schemas(old, new, &place, less);
        } else if without_text(old) != without_text(new) {
            less.push(Less::Changed(place));
        }
    }
}

fn without_text(schema: &Value) -> Value {
    let mut schema = schema.clone();
    if let Some(words) = schema.as_object_mut() {
        words.retain(|word, _| !WORDS_OF_TEXT.contains(&word.as_str()));
    }
    schema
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
