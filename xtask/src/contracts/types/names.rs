//! The names that the types have in the code. What a schema does not name is here, and what is not here is a problem:
//! no name is invented by a machine.

/// The forms of `nucifraga_contracts::form`, each with its pattern.
const FORMS: [(&str, &str); 18] = [
    ("^[0-9a-f]{64}$", "Digest"),
    (
        "^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9]\\.[0-9]{3}Z$",
        "Moment",
    ),
    (
        "^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$",
        "Uuid",
    ),
    (
        "^(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)$",
        "Version",
    ),
    (
        "^(?!(con|prn|aux|nul|(com|lpt)[0-9])$)[a-z0-9_-]{1,64}$",
        "Identifier",
    ),
    ("^NUC_[A-Z]+(_[A-Z0-9]+)+$", "ErrorCode"),
    ("^[A-Za-z0-9_-]+$", "Base64url"),
    ("^[a-z][a-z0-9-]{0,31}$", "ModuleName"),
    ("^[a-z][a-z0-9_]*(\\.[a-z][a-z0-9_]*)*$", "FunctionName"),
    (
        "^(?!.*/(con|prn|aux|nul|(com|lpt)[0-9])(/|$))keys/[a-z0-9_-]+/[a-z0-9_-]+$",
        "KeyPath",
    ),
    (
        "^(?!.*/(con|prn|aux|nul|(com|lpt)[0-9])(/|$))streams/[a-z]+/[a-z0-9_-]+$",
        "StreamPath",
    ),
    (
        "^(?!.*/(con|prn|aux|nul|(com|lpt)[0-9])(/|$))(blobs|streams|keys)/[a-z0-9_-]+(/[a-z0-9_-]+)+$",
        "ObjectPath",
    ),
    (
        "^(?!streams/feed/)(?!.*/(con|prn|aux|nul|(com|lpt)[0-9])(/|$))(format|installation|(blobs|streams|keys)/[a-z0-9_-]+(/[a-z0-9_-]+)+)$",
        "BackupPath",
    ),
    (
        "^(?!.*/(con|prn|aux|nul|(com|lpt)[0-9])(/|$))(format|installation|(blobs|streams|keys)/[a-z0-9_-]+(/[a-z0-9_-]+)+)$",
        "StoragePath",
    ),
    // As many bytes as a key, and as many as a signature.
    ("^[A-Za-z0-9_-]{43}$", "Bytes<32>"),
    ("^[A-Za-z0-9_-]{86}$", "Bytes<64>"),
    ("^[0-9a-f]{2}$", "TwoDigits"),
    ("^[0-9]{4}(0[1-9]|1[0-2])$", "Month"),
];

/// A list of words that several contracts have, by the name of its field.
const SHARED: [(&str, &str); 4] = [
    ("class", "Class"),
    ("kind", "StreamKind"),
    ("order", "RestoreOrder"),
    ("place", "RestorePlace"),
];

/// The lists whose field has already given its name to another one.
const SHARED_BESIDES: [(&str, &[&str], &str); 1] = [(
    "kind",
    &["proposal", "mandate", "uses", "audit"],
    "HeadKind",
)];

/// The two sides of a field that is one of two objects, by the type that has it.
const SIDES: [(&str, [&str; 2]); 1] = [("StoredEventBody", ["Encrypted", "Clear"])];

/// The form of a pattern, in a contract of this major version.
pub(super) fn form(pattern: &str, major: u64) -> Option<String> {
    if pattern == release(major) {
        return Some(format!("Release<{major}>"));
    }
    of(&FORMS, pattern).map(str::to_owned)
}

/// The pattern of the versions of a contract. It is the only one that says a number.
pub(super) fn release(major: u64) -> String {
    format!("^{major}\\.(0|[1-9][0-9]*)\\.(0|[1-9][0-9]*)$")
}

/// The name of these words, which several contracts have in this field.
pub(super) fn shared(field: &str, words: &[String]) -> Option<&'static str> {
    let besides = SHARED_BESIDES
        .iter()
        .find(|(one, list, _)| *one == field && words == *list);
    besides
        .map(|(_, _, name)| *name)
        .or_else(|| of(&SHARED, field))
}

pub(super) fn sides(owner: &str) -> Option<[&'static str; 2]> {
    of(&SIDES, owner)
}

fn of<T: Copy>(table: &[(&str, T)], key: &str) -> Option<T> {
    table
        .iter()
        .find(|(one, _)| *one == key)
        .map(|(_, value)| *value)
}

/// `stored_event` or `refused-by.model`, as the name of a type.
pub(super) fn pascal(name: &str) -> String {
    let words = name.split(['_', '-', '.', ' ']);
    words
        .filter_map(|word| {
            let mut letters = word.chars();
            let first = letters.next()?.to_ascii_uppercase();
            Some(format!("{first}{}", letters.as_str()))
        })
        .collect()
}

/// The name of one item of a list: `files` has a `file`.
pub(super) fn singular(name: &str) -> &str {
    name.strip_suffix('s').unwrap_or(name)
}
