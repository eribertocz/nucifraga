//! The forms of the texts: each one is a `pattern` of the schemas, with what FMT-1 asks besides, and `cargo xtask types`
//! knows which.

mod parts;

use crate::base64url::is_exact;
use parts::{all, digits, is_joined, is_name, is_number, numbers};

/// What a text has to look like.
pub trait Form {
    /// Whether this text has the form.
    fn admits(text: &str) -> bool;
}

/// Any text.
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct Free;

impl Form for Free {
    fn admits(_: &str) -> bool {
        true
    }
}

/// A figure, with the decimals that its module gave (FMT-1.2): `1.5` and `1.50` are two texts.
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct Figure;

impl Form for Figure {
    fn admits(text: &str) -> bool {
        let positive = text.strip_prefix('-').unwrap_or(text);
        let is_zero = positive.chars().all(|one| matches!(one, '0' | '.'));
        let has_form = match positive.split_once('.') {
            Some((whole, decimals)) => {
                is_number(whole)
                    && !decimals.is_empty()
                    && all(decimals, |one| one.is_ascii_digit())
            }
            None => is_number(positive),
        };
        has_form && !(is_zero && text.starts_with('-'))
    }
}

/// An instant in UTC, `YYYY-MM-DDTHH:MM:SS.mmmZ` of a day that exists (FMT-1.4). Two of them are in
/// the order of their time.
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct Moment;

impl Form for Moment {
    fn admits(text: &str) -> bool {
        const SHAPE: &str = "0000-00-00T00:00:00.000Z";
        let same_signs = text.len() == SHAPE.len()
            && text
                .bytes()
                .zip(SHAPE.bytes())
                .all(|(one, sign)| match sign {
                    b'0' => one.is_ascii_digit(),
                    _ => one == sign,
                });
        let number = |from: usize, digits: usize| -> u32 {
            let part = text.get(from..from.saturating_add(digits));
            part.and_then(|part| part.parse().ok()).unwrap_or(0)
        };
        let days = days_of_month(number(0, 4), number(5, 2));
        same_signs
            && (1..=days).contains(&number(8, 2))
            && number(11, 2) < 24
            && number(14, 2) < 60
            && number(17, 2) < 60
    }
}

/// A month that does not exist has none.
fn days_of_month(year: u32, month: u32) -> u32 {
    let is_leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap => 29,
        2 => 28,
        _ => 0,
    }
}

/// The 32 bytes of a SHA-256, in lower case hexadecimal digits (FMT-2.1).
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct Digest;

impl Form for Digest {
    fn admits(text: &str) -> bool {
        digits(text, 64)
    }
}

/// An identifier made at random, in its five groups.
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct Uuid;

impl Form for Uuid {
    fn admits(text: &str) -> bool {
        let groups = text.split('-').map(str::len);
        let hexadecimal = text.split('-').all(|group| digits(group, group.len()));
        groups.eq([8, 4, 4, 4, 12]) && hexadecimal
    }
}

/// An identifier inside the storage.
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct Identifier;

impl Form for Identifier {
    fn admits(text: &str) -> bool {
        text.len() <= 64 && is_name(text)
    }
}

/// A code of an error, `NUC_…`.
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct ErrorCode;

impl Form for ErrorCode {
    fn admits(text: &str) -> bool {
        let Some((area, rest)) = text
            .strip_prefix("NUC_")
            .and_then(|text| text.split_once('_'))
        else {
            return false;
        };
        let word = |word: &str| all(word, |one| one.is_ascii_uppercase() || one.is_ascii_digit());
        !area.is_empty() && all(area, |one| one.is_ascii_uppercase()) && {
            let mut words = rest.split('_');
            words.all(|one| !one.is_empty() && word(one))
        }
    }
}

/// A binary value in base64url without filling and without bits left over (FMT-1.4).
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct Base64url;

impl Form for Base64url {
    fn admits(text: &str) -> bool {
        let admitted = |one: u8| one.is_ascii_alphanumeric() | (one == b'-') | (one == b'_');
        // Without stopping at the first wrong one, the compiler looks at many at once.
        text.bytes().fold(true, |all, one| all & admitted(one)) && is_exact(text)
    }
}

/// A version of a program, `1.2.3`.
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct Version;

impl Form for Version {
    fn admits(text: &str) -> bool {
        numbers(text).is_some()
    }
}

/// A version whose first number is this one.
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct Release<const MAJOR: u64>;

impl<const MAJOR: u64> Form for Release<MAJOR> {
    fn admits(text: &str) -> bool {
        numbers(text).is_some_and(|[major, ..]| major == MAJOR.to_string())
    }
}

/// The name of a module of the platform.
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct ModuleName;

impl Form for ModuleName {
    fn admits(text: &str) -> bool {
        let admitted = |one: char| one.is_ascii_lowercase() || one.is_ascii_digit() || one == '-';
        text.len() <= 32
            && text.starts_with(|one: char| one.is_ascii_lowercase())
            && all(text, admitted)
    }
}

/// The identifier of a function of a module, `area.name`.
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct FunctionName;

impl Form for FunctionName {
    fn admits(text: &str) -> bool {
        let admitted = |one| matches!(one, 'a'..='z' | '0'..='9' | '_');
        text.split('.').all(|part| {
            part.starts_with(|one: char| one.is_ascii_lowercase()) && all(part, admitted)
        })
    }
}

/// The path of a key: `keys/<owner>/<name>`.
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct KeyPath;

impl Form for KeyPath {
    fn admits(text: &str) -> bool {
        is_joined(text, &["keys"]) && text.split('/').count() == 3
    }
}

/// The folder of a stream: `streams/<kind>/<id>`.
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct StreamPath;

impl Form for StreamPath {
    fn admits(text: &str) -> bool {
        let kind = text.split('/').nth(1).unwrap_or_default();
        is_joined(text, &["streams"])
            && text.split('/').count() == 3
            && all(kind, |one| one.is_ascii_lowercase())
    }
}

/// The path of a blob, of a part of a stream or of a key.
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct ObjectPath;

impl Form for ObjectPath {
    fn admits(text: &str) -> bool {
        is_joined(text, &["blobs", "streams", "keys"]) && text.split('/').count() >= 3
    }
}

/// The path of a file of a backup, which never has the feeds (STO-4.1).
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct BackupPath;

impl Form for BackupPath {
    fn admits(text: &str) -> bool {
        matches!(text, "format" | "installation")
            || (ObjectPath::admits(text) && !text.starts_with("streams/feed/"))
    }
}

/// The path of any file of the storage that a record or a check may name.
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct StoragePath;

impl Form for StoragePath {
    fn admits(text: &str) -> bool {
        matches!(text, "format" | "installation") || ObjectPath::admits(text)
    }
}

/// So many bytes, in base64url (FMT-1.4).
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct Bytes<const COUNT: usize>;

impl<const COUNT: usize> Form for Bytes<COUNT> {
    fn admits(text: &str) -> bool {
        text.len() == COUNT.saturating_mul(4).div_ceil(3) && Base64url::admits(text)
    }
}

/// Two lower case hexadecimal digits.
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct TwoDigits;

impl Form for TwoDigits {
    fn admits(text: &str) -> bool {
        digits(text, 2)
    }
}

/// A month, `YYYYMM`.
#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct Month;

impl Form for Month {
    fn admits(text: &str) -> bool {
        let month = text.get(4..).unwrap_or_default();
        text.len() == 6 && all(text, |one| one.is_ascii_digit()) && ("01"..="12").contains(&month)
    }
}
