//! The canonical form of a document (FMT-1.1, FMT-1.2, FMT-1.5).

use serde_json::Value;

/// How many levels of objects and lists a document may have.
const DEEPEST: usize = 100;
/// 2^53-1: the greatest number, with its sign or without it.
const GREATEST: u64 = 9_007_199_254_740_991;

/// The document that these bytes are, if they are exactly its canonical form. So a repeated name, a number that is
/// written in another way or a space that is left over are refused without looking for them.
pub(crate) fn read(bytes: &[u8]) -> Option<Value> {
    let value: Value = serde_json::from_slice(bytes).ok()?;
    (admitted(&value, DEEPEST) && write(&value) == bytes).then_some(value)
}

/// Its canonical form, in UTF-8. The numbers of the document are whole, as [`read`] leaves them.
pub(crate) fn write(value: &Value) -> Vec<u8> {
    let mut text = String::new();
    write_in(value, &mut text);
    text.into_bytes()
}

fn admitted(value: &Value, levels: usize) -> bool {
    match value {
        Value::Number(number) => number
            .as_i64()
            .is_some_and(|number| number.unsigned_abs() <= GREATEST),
        Value::Array(list) => levels
            .checked_sub(1)
            .is_some_and(|left| list.iter().all(|one| admitted(one, left))),
        Value::Object(members) => levels
            .checked_sub(1)
            .is_some_and(|left| members.values().all(|one| admitted(one, left))),
        Value::Null | Value::Bool(_) | Value::String(_) => true,
    }
}

fn write_in(value: &Value, text: &mut String) {
    match value {
        Value::Null => text.push_str("null"),
        Value::Bool(true) => text.push_str("true"),
        Value::Bool(false) => text.push_str("false"),
        Value::Number(number) => text.push_str(&number.to_string()),
        Value::String(string) => write_text(string, text),
        Value::Array(list) => {
            text.push('[');
            for (at, one) in list.iter().enumerate() {
                if at > 0 {
                    text.push(',');
                }
                write_in(one, text);
            }
            text.push(']');
        }
        Value::Object(members) => {
            // RFC 8785 puts the names in the order of their units of UTF-16.
            let mut members: Vec<(&String, &Value)> = members.iter().collect();
            members.sort_by(|(one, _), (other, _)| one.encode_utf16().cmp(other.encode_utf16()));
            text.push('{');
            for (at, (name, one)) in members.into_iter().enumerate() {
                if at > 0 {
                    text.push(',');
                }
                write_text(name, text);
                text.push(':');
                write_in(one, text);
            }
            text.push('}');
        }
    }
}

fn write_text(string: &str, text: &mut String) {
    text.push('"');
    for character in string.chars() {
        match character {
            '"' => text.push_str("\\\""),
            '\\' => text.push_str("\\\\"),
            '\u{8}' => text.push_str("\\b"),
            '\t' => text.push_str("\\t"),
            '\n' => text.push_str("\\n"),
            '\u{c}' => text.push_str("\\f"),
            '\r' => text.push_str("\\r"),
            '\u{0}'..='\u{1f}' => text.push_str(&format!("\\u{:04x}", u32::from(character))),
            _ => text.push(character),
        }
    }
    text.push('"');
}
