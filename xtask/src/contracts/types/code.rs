//! The text of a module while it is written.

use std::collections::BTreeSet;

/// What a module may use, and where it is in the crate.
const USED: [(&str, &str); 13] = [
    ("Contract", "Contract"),
    ("DistinctList", "DistinctList"),
    ("Fields", "fields::Fields"),
    ("Json", "Json"),
    ("List", "List"),
    ("Members", "fields::Members"),
    ("Object", "Object"),
    ("Refusal", "Refusal"),
    ("Shape", "Shape"),
    ("Text", "Text"),
    ("Whole", "Whole"),
    ("Word", "Word"),
    ("form", "form"),
];

/// A module: what it is, for whoever looks for it, and its definitions in their order.
pub(super) struct Code {
    pub(super) about: String,
    pub(super) definitions: Vec<String>,
}

impl Code {
    /// Its definitions, after the names that they use.
    pub(super) fn text(&self) -> String {
        let definitions = self.definitions.join("\n\n");
        let words = definitions.split(|one: char| !(one.is_alphanumeric() || one == '_'));
        let words: BTreeSet<&str> = words.collect();
        let used = USED.iter().filter(|(name, _)| words.contains(name));
        let used: Vec<&str> = used.map(|(_, path)| *path).collect();
        format!("use crate::{{{}}};\n\n{definitions}\n", used.join(", "))
    }
}
