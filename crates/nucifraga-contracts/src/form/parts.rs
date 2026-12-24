//! What several forms have in common.

pub(super) fn all(text: &str, admitted: impl Fn(char) -> bool) -> bool {
    text.chars().all(admitted)
}

/// Lower case hexadecimal digits, as many as said.
pub(super) fn digits(text: &str, length: usize) -> bool {
    text.len() == length && all(text, |one| matches!(one, '0'..='9' | 'a'..='f'))
}

/// `0`, or digits that do not begin with it.
pub(super) fn is_number(text: &str) -> bool {
    let begins_well = text == "0" || !text.starts_with('0');
    !text.is_empty() && begins_well && all(text, |one| one.is_ascii_digit())
}

/// The three numbers of `1.2.3`.
pub(super) fn numbers(text: &str) -> Option<[&str; 3]> {
    let mut parts = text.split('.');
    let numbers = [parts.next()?, parts.next()?, parts.next()?];
    let whole = parts.next().is_none() && numbers.into_iter().all(is_number);
    whole.then_some(numbers)
}

/// A name inside the storage: `[a-z0-9_-]+`, and none that Windows reserves (FMT-3.1).
pub(super) fn is_name(text: &str) -> bool {
    let admitted = |one| matches!(one, 'a'..='z' | '0'..='9' | '_' | '-');
    !text.is_empty() && all(text, admitted) && !is_reserved(text)
}

/// Whether Windows takes it for a device, in lower case.
fn is_reserved(name: &str) -> bool {
    let port = name.strip_suffix(|one: char| one.is_ascii_digit());
    matches!(name, "con" | "prn" | "aux" | "nul") || matches!(port, Some("com" | "lpt"))
}

/// Names joined by `/`, of which the first is one of these.
pub(super) fn is_joined(text: &str, first: &[&str]) -> bool {
    let begins = text.split('/').next().unwrap_or_default();
    first.contains(&begins) && text.split('/').all(is_name)
}
