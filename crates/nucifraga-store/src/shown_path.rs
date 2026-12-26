//! How the path of something that is not ours is told: it may have any name (TXT-1.5).

use std::ffi::OsStr;
use std::path::is_separator;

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

/// A text with each character that is not seen, or not well, as its number (TXT-1.5).
pub fn legible(text: &str) -> String {
    let mut shown = String::new();
    for one in text.chars() {
        if is_unseen(one) {
            shown.push_str(&number(one));
        } else {
            shown.push(one);
        }
    }
    shown
}

/// The same of a path, of which a space at the beginning or at the end of any of its parts is not seen either.
pub fn legible_path(path: &str) -> String {
    let parts = path.split_inclusive(is_separator).map(|part| {
        let name = part.strip_suffix(is_separator).unwrap_or(part);
        let separator = part.strip_prefix(name).unwrap_or_default();
        legible_name(name) + separator
    });
    parts.collect()
}

fn legible_name(name: &str) -> String {
    let (first, rest) = name
        .strip_prefix(' ')
        .map_or(("", name), |rest| (" ", rest));
    let (rest, last) = rest
        .strip_suffix(' ')
        .map_or((rest, ""), |rest| (rest, " "));
    let [first, last] = [first, last].map(|end| end.chars().map(number).collect::<String>());
    format!("{first}{}{last}", legible(rest))
}

fn number(one: char) -> String {
    format!("U+{:04X}", u32::from(one))
}

fn is_unseen(one: char) -> bool {
    let is_of_the_list = matches!(
        one,
        '\u{ad}'
            | '\u{34f}'
            | '\u{61c}'
            | '\u{115f}'
            | '\u{1160}'
            | '\u{17b4}'..='\u{17b5}'
            | '\u{180b}'..='\u{180f}'
            | '\u{200b}'..='\u{200f}'
            | '\u{2028}'..='\u{202e}'
            | '\u{2060}'..='\u{206f}'
            | '\u{2800}'
            | '\u{3164}'
            | '\u{fe00}'..='\u{fe0f}'
            | '\u{feff}'
            | '\u{ffa0}'
            | '\u{fff0}'..='\u{fffb}'
            | '\u{13430}'..='\u{1343f}'
            | '\u{1bca0}'..='\u{1bca3}'
            | '\u{1d173}'..='\u{1d17a}'
            | '\u{e0000}'..='\u{e0fff}'
    );
    is_of_the_list || one.is_control() || one.is_whitespace() && one != ' '
}

/// A path as it is told: as `legible_path` and, if it is longer than what a report admits, only its beginning.
pub(crate) fn shown_path(path: &str) -> Option<StoredPath> {
    StoredPath::as_it_came(legible_path(path).chars().take(LONGEST).collect()).ok()
}
