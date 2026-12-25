//! How the path of something that is not ours is told: it may have any name (TXT-1.5).

use std::ffi::OsStr;

use nucifraga_ports::StoredPath;

/// The longest path that a report admits.
const LONGEST: usize = 300;

/// A name or a path of the disk, with each byte that is not text as `%FF`. What is shown may lead to nothing.
pub fn shown_name(name: &OsStr) -> String {
    let mut shown = String::new();
    for chunk in name.as_encoded_bytes().utf8_chunks() {
        shown.push_str(chunk.valid());
        encode(chunk.invalid(), &mut shown);
    }
    shown
}

/// Adds each byte as `%FF`.
pub(crate) fn encode(bytes: &[u8], written: &mut String) {
    written.extend(bytes.iter().map(|byte| format!("%{byte:02X}")));
}

/// The path with its control characters as their numbers and, if it is longer than what a report admits, only its beginning.
pub(crate) fn shown_path(path: &str) -> Option<StoredPath> {
    let shown = |one: char| match one {
        one if one.is_control() => format!("U+{:04X}", u32::from(one)),
        one => one.to_string(),
    };
    let shown: String = path.chars().map(shown).collect();
    StoredPath::as_it_came(shown.chars().take(LONGEST).collect()).ok()
}
