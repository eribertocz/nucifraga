//! The patterns of the schemas, one by one. The program names no library for them, and they are few: one that is not
//! here fits nothing.

use crate::base64url;

/// Names that Windows keeps for itself (FMT-3.1).
const RESERVED: [&str; 4] = ["con", "prn", "aux", "nul"];

pub(super) fn fits(pattern: &str, text: &str) -> bool {
    match pattern {
        r"^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$" => is_version(text),
        r"^1\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$" => text.starts_with("1.") && is_version(text),
        "^(?!(con|prn|aux|nul|(com|lpt)[0-9])$)[a-z0-9_-]{1,64}$" => {
            text.len() <= 64 && is_name(text) && !is_reserved(text)
        }
        "^(?!.*/(con|prn|aux|nul|(com|lpt)[0-9])(/|$))(format|installation|(blobs|streams|keys)/[a-z0-9_-]+(/[a-z0-9_-]+)+)$" => {
            matches!(text, "format" | "installation") || is_path(text)
        }
        "^(?!.*/(con|prn|aux|nul|(com|lpt)[0-9])(/|$))keys/[a-z0-9_-]+/[a-z0-9_-]+$" => {
            text.starts_with("keys/") && is_path(text) && text.split('/').count() == 3
        }
        "^NUC_[A-Z]+(_[A-Z0-9]+)+$" => is_code(text),
        "^[0-9]{4}(0[1-9]|1[0-2])$" => is_month(text),
        r"^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9]\.[0-9]{3}Z$" => {
            is_instant(text)
        }
        "^[0-9a-f]{2}$" => text.len() == 2 && is_hexadecimal(text),
        "^[0-9a-f]{64}$" => text.len() == 64 && is_hexadecimal(text),
        "^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$" => is_uuid(text),
        "^[A-Za-z0-9_-]+$" => !text.is_empty() && text.bytes().all(is_of_base64url),
        "^[A-Za-z0-9_-]{43}$" => is_binary(text, 32),
        "^[A-Za-z0-9_-]{86}$" => is_binary(text, 64),
        _ => false,
    }
}

/// An installation, in the 36 characters of a UUID.
pub(crate) fn is_uuid(text: &str) -> bool {
    let lengths = text.split('-').map(str::len);
    lengths.eq([8, 4, 4, 4, 12]) && text.split('-').all(is_hexadecimal)
}

/// `<yyyymm>`.
pub(crate) fn is_month(text: &str) -> bool {
    let (year, month) = text.split_at_checked(4).unwrap_or_default();
    is_number(year, 4) && is_number(month, 2) && ("01"..="12").contains(&month)
}

/// This many digits.
pub(crate) fn is_number(text: &str, digits: usize) -> bool {
    text.len() == digits && text.bytes().all(|one| one.is_ascii_digit())
}

fn is_hexadecimal(text: &str) -> bool {
    text.bytes()
        .all(|one| matches!(one, b'0'..=b'9' | b'a'..=b'f'))
}

/// The pattern says only how it is written. Besides, it has no bits left over (FMT-1.4).
fn is_binary(text: &str, bytes: usize) -> bool {
    base64url::read(text).is_some_and(|read| read.len() == bytes)
}

fn is_of_base64url(character: u8) -> bool {
    character.is_ascii_alphanumeric() || matches!(character, b'_' | b'-')
}

fn is_version(text: &str) -> bool {
    let whole = |part: &str| {
        !part.is_empty()
            && part.bytes().all(|one| one.is_ascii_digit())
            && (part == "0" || !part.starts_with('0'))
    };
    text.split('.').count() == 3 && text.split('.').all(whole)
}

fn is_name(text: &str) -> bool {
    let of_name = |one| matches!(one, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-');
    !text.is_empty() && text.bytes().all(of_name)
}

fn is_reserved(text: &str) -> bool {
    let numbered = |name: &str| {
        text.strip_prefix(name)
            .is_some_and(|number| is_number(number, 1))
    };
    RESERVED.contains(&text) || numbered("com") || numbered("lpt")
}

/// A path of the storage, without the two files that it has alone.
fn is_path(text: &str) -> bool {
    let Some((first, rest)) = text.split_once('/') else {
        return false;
    };
    matches!(first, "blobs" | "streams" | "keys")
        && rest.contains('/')
        && rest
            .split('/')
            .all(|part| is_name(part) && !is_reserved(part))
}

fn is_code(text: &str) -> bool {
    let mut parts = text.split('_');
    let first = parts.next() == Some("NUC");
    let area = parts
        .next()
        .is_some_and(|area| !area.is_empty() && area.bytes().all(|one| one.is_ascii_uppercase()));
    let mut left = parts.clone();
    let words = parts.all(|word| {
        let of_word = |one: u8| one.is_ascii_uppercase() || one.is_ascii_digit();
        !word.is_empty() && word.bytes().all(of_word)
    });
    first && area && words && left.next().is_some()
}

/// An instant of a day that exists (FMT-1.4).
fn is_instant(text: &str) -> bool {
    let shape: String = text
        .chars()
        .map(|one| if one.is_ascii_digit() { '0' } else { one })
        .collect();
    if shape != "0000-00-00T00:00:00.000Z" {
        return false;
    }
    let number = |from: usize, to: usize| -> u32 {
        let digits = text.get(from..to).unwrap_or_default();
        digits.parse().unwrap_or(u32::MAX)
    };
    let (year, month, day) = (number(0, 4), number(5, 7), number(8, 10));
    (1..=days(year, month)).contains(&day)
        && number(11, 13) < 24
        && number(14, 16) < 60
        && number(17, 19) < 60
}

/// How many days a month has: none, if it does not exist.
fn days(year: u32, month: u32) -> u32 {
    let leap = year.is_multiple_of(4) && !year.is_multiple_of(100) || year.is_multiple_of(400);
    match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        _ => 0,
    }
}
