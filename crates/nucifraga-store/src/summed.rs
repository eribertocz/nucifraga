//! The lines with which an object begins. The first one proves it: the SHA-256 of all that follows it (FMT-3.9).

use nucifraga_contracts::Hash;

/// The 64 digits and their line feed.
pub(crate) const LENGTH_OF_LINE: usize = 65;

/// The line that proves a content.
pub(crate) fn line(content: &[u8]) -> String {
    format!("{}\n", Hash::of_bytes(content).as_str())
}

/// The content with its line before it.
pub(crate) fn summed(content: &[u8]) -> Vec<u8> {
    [line(content).as_bytes(), content].concat()
}

/// The content of an object. Nothing, if its line does not match.
pub(crate) fn content(object: &[u8]) -> Option<&[u8]> {
    let (line, content) = object.split_at_checked(LENGTH_OF_LINE)?;
    let sum = line.strip_suffix(b"\n")?;
    (Hash::of_bytes(content).as_str().as_bytes() == sum).then_some(content)
}

/// The first line, without its line feed, and what follows it. Nothing, if there is no line.
pub(crate) fn first_line(content: &[u8]) -> Option<(&[u8], &[u8])> {
    let mut parts = content.splitn(2, |byte| *byte == b'\n');
    parts.next().zip(parts.next())
}
