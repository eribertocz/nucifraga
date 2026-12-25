//! The canonical form: RFC 8785 (FMT-1.1).

use crate::Json;

impl Json {
    /// Its only canonical form, in UTF-8. The same document gives the same bytes everywhere (CON-1.2).
    pub fn canonical(&self) -> Vec<u8> {
        let mut written = String::new();
        write(self, &mut written);
        written.into_bytes()
    }
}

fn write(json: &Json, to: &mut String) {
    match json {
        Json::Null => to.push_str("null"),
        Json::Truth(true) => to.push_str("true"),
        Json::Truth(false) => to.push_str("false"),
        Json::Number(number) => to.push_str(&number.get().to_string()),
        Json::Text(text) => write_text(text, to),
        Json::List(items) => {
            to.push('[');
            for (at, item) in items.iter().enumerate() {
                separate(at, to);
                write(item, to);
            }
            to.push(']');
        }
        Json::Object(object) => {
            to.push('{');
            for (at, (name, value)) in object.members().enumerate() {
                separate(at, to);
                write_text(name, to);
                to.push(':');
                write(value, to);
            }
            to.push('}');
        }
    }
}

fn separate(at: usize, to: &mut String) {
    if at > 0 {
        to.push(',');
    }
}

fn write_text(text: &str, to: &mut String) {
    to.push('"');
    // Without stopping at the first one, the compiler looks at many at once.
    let has_escapes = text.bytes().fold(false, |any, one| {
        any | (one < b' ') | (one == b'"') | (one == b'\\')
    });
    if has_escapes {
        write_escaped(text, to);
    } else {
        to.push_str(text);
    }
    to.push('"');
}

fn write_escaped(text: &str, to: &mut String) {
    for character in text.chars() {
        match character {
            '"' => to.push_str("\\\""),
            '\\' => to.push_str("\\\\"),
            '\u{8}' => to.push_str("\\b"),
            '\t' => to.push_str("\\t"),
            '\n' => to.push_str("\\n"),
            '\u{c}' => to.push_str("\\f"),
            '\r' => to.push_str("\\r"),
            '\0'..='\u{1f}' => to.push_str(&format!("\\u{:04x}", u32::from(character))),
            _ => to.push(character),
        }
    }
}
