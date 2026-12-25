//! How the path of something that is not ours is told: it may have any name (TXT-1.5).

use std::ffi::OsStr;

use nucifraga_ports::StoredPath;

/// The longest path that a report admits.
const LONGEST: usize = 300;

/// In the place of what is not text. No name of ours has it.
pub(crate) const NOT_TEXT: char = char::REPLACEMENT_CHARACTER;

/// A name of the disk, which may not be text. What is shown then leads to nothing.
pub(crate) fn shown_name(name: &OsStr) -> String {
    name.to_string_lossy().into_owned()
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
