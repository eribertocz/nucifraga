//! Documents that are almost valid: some have something that the schema refuses, and others only something else that it
//! admits. They are the same in every run (ENG-1.5).

use serde_json::{Value, json};

/// Characters that some form admits, and some that none does.
const CHARACTERS: [char; 20] = [
    'a',
    'f',
    'g',
    'z',
    'A',
    'Z',
    '0',
    '1',
    '9',
    '.',
    '-',
    '_',
    '/',
    ':',
    'T',
    '~',
    ' ',
    '\n',
    '\u{e9}',
    '\u{1f602}',
];
/// Texts near what the forms admit. Those of the examples are added to them.
const TEXTS: [&str; 43] = [
    "",
    "format",
    "installation",
    "lock",
    "blobs/ab/cd",
    "blobs/ab",
    "keys/_/names",
    "keys/a/b/c",
    "streams/feed/r1/000000000001",
    "streams/feed",
    "streams/feedback/a/1",
    "streams/audit/a",
    "streams/Audit/a",
    "streams/a1/a",
    "2026-12-31T23:59:59.999Z",
    "2026-02-28T00:00:00.000Z",
    "2024-02-29T00:00:00.000Z",
    "1900-02-29T00:00:00.000Z",
    "2000-02-29T00:00:00.000Z",
    "2026-04-30T00:00:00.000Z",
    "2026-11-31T00:00:00.000Z",
    "Zm9vYmE",
    "1.0.0",
    "1.10.200",
    "2.0.0",
    "1.0",
    "1.0.01",
    "NUC_A_B",
    "NUC_A",
    "NUC_A1_B",
    "NUC_A_1",
    "a.b_c",
    "a-b",
    "con",
    "com1",
    "streams/con/a",
    "blobs/ab/nul",
    "202701",
    "202712",
    "202713",
    "202700",
    "7f",
    "7g",
];
/// Around the maximums of the schemas.
const LENGTHS: [usize; 16] = [
    32, 33, 38, 40, 41, 60, 61, 64, 65, 100, 101, 200, 201, 300, 500, 501,
];

pub(super) struct Alterations {
    state: u64,
    texts: Vec<Value>,
}

impl Alterations {
    pub(super) fn of(examples: &[Value]) -> Self {
        let mut texts: Vec<Value> = TEXTS.iter().map(|text| json!(text)).collect();
        texts.extend(LENGTHS.iter().map(|length| json!("a".repeat(*length))));
        for example in examples {
            let places = places(example);
            let values = places.iter().filter_map(|place| example.pointer(place));
            texts.extend(values.filter(|value| value.is_string()).cloned());
        }
        Self { state: 1, texts }
    }

    pub(super) fn next(&mut self, examples: &[Value]) -> Value {
        let mut document = self.one_of(examples);
        for _ in 0..=self.below(3) {
            let places = places(&document);
            let place = self.one_of(&places);
            self.alter(document.pointer_mut(&place).unwrap());
        }
        document
    }

    /// A text near what some form admits.
    pub(super) fn near(&mut self) -> String {
        let Value::String(mut text) = self.text() else {
            return String::new();
        };
        for _ in 0..self.below(3) {
            self.alter_text(&mut text);
        }
        text
    }

    /// One of the numbers below this one: xorshift, which is enough to choose.
    fn below(&mut self, limit: usize) -> usize {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        let chosen = usize::try_from(self.state >> 32).unwrap();
        chosen.checked_rem(limit).unwrap()
    }

    fn one_of<T: Clone>(&mut self, list: &[T]) -> T {
        list[self.below(list.len())].clone()
    }

    fn alter(&mut self, value: &mut Value) {
        if self.below(8) == 0 {
            *value = self.another();
            return;
        }
        match value {
            Value::Null | Value::Bool(_) => *value = self.another(),
            Value::Number(number) => {
                let near = number.as_i64().unwrap().saturating_sub(1);
                *value = self.one_of(&[
                    json!(near),
                    json!(near.saturating_add(2)),
                    json!(0),
                    json!(-1),
                    json!(6),
                ]);
            }
            Value::String(text) => {
                if self.below(2) == 0 {
                    *value = self.text();
                } else {
                    self.alter_text(text);
                }
            }
            Value::Array(items) => {
                let item = items.first().cloned().unwrap_or(json!("a"));
                match self.below(3) {
                    0 => items.push(item),
                    1 => items.push(self.text()),
                    _ => drop(items.pop()),
                }
            }
            Value::Object(members) => {
                let names: Vec<String> = members.keys().cloned().collect();
                let known = ["module", "module_code", "same_as", "unknown", "key", "data"];
                if self.below(2) == 0 && !names.is_empty() {
                    members.remove(&self.one_of(&names));
                } else {
                    members.insert(self.one_of(&known).to_owned(), self.another());
                }
            }
        }
    }

    fn alter_text(&mut self, text: &mut String) {
        let mut characters: Vec<char> = text.chars().collect();
        let at = self.below(characters.len().saturating_add(1));
        match self.below(3) {
            0 => characters.insert(at, self.one_of(&CHARACTERS)),
            1 if at < characters.len() => characters[at] = self.one_of(&CHARACTERS),
            _ if at < characters.len() => drop(characters.remove(at)),
            _ => {}
        }
        *text = String::from_iter(characters);
    }

    fn text(&mut self) -> Value {
        let texts = self.texts.clone();
        self.one_of(&texts)
    }

    fn another(&mut self) -> Value {
        let text = self.text();
        self.one_of(&[
            json!(null),
            json!(true),
            json!(0),
            json!(9_007_199_254_740_991_i64),
            json!([]),
            json!({}),
            json!(["a", "b"]),
            json!([text]),
            json!({"number": 1, "hash": "ab".repeat(32)}),
            json!({"key": "keys/_/a", "data": "A".repeat(38)}),
            text.clone(),
            text,
        ])
    }
}

/// Every value of a document, by its JSON Pointer.
pub(super) fn places(document: &Value) -> Vec<String> {
    let mut found = vec![String::new()];
    let mut at = 0;
    while let Some(place) = found.get(at).cloned() {
        match document.pointer(&place) {
            Some(Value::Object(members)) => {
                found.extend(members.keys().map(|name| format!("{place}/{name}")));
            }
            Some(Value::Array(items)) => {
                found.extend((0..items.len()).map(|item| format!("{place}/{item}")));
            }
            _ => {}
        }
        at = at.saturating_add(1);
    }
    found
}
