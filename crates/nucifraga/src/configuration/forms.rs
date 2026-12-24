//! The forms of the values that have nothing inside.

use std::net::IpAddr;
use std::path::Path;

use nucifraga_contracts::form::{Figure, Form as _};
use toml::Value;

use super::address::parts;

/// What a value has to look like.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Form {
    /// A whole number between two, both included.
    Number(i64, i64),
    /// `true` or `false`.
    Truth,
    /// Any text but an empty one.
    Name,
    /// A list of them.
    Names,
    /// One of these words.
    OneOf(&'static [&'static str]),
    /// An address of the network.
    Address(Address),
    /// The IP address where it listens.
    IpAddress,
    /// The complete path of a folder.
    Folder,
    /// `UTC`, or a name of the list of time zones, such as `Europe/Madrid`.
    Zone,
    /// A time between two, both included: a number with `m`, `h` or `d`.
    Span(&'static str, &'static str),
    /// Three capital letters.
    Currency,
    /// A figure of money, in text.
    Price,
    /// The same, greater than 0.
    Amount,
}

/// Which addresses.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Address {
    /// That of Nucifraga, without a path: `https`, or `http://localhost` with its port (DEL-4.3).
    Own,
    /// That of a provider: the same, and it may have a path.
    Issuer,
    /// Only `https`.
    Https,
    /// `http` or `https`.
    Any,
}

impl Form {
    pub(super) fn admits(self, value: &Value) -> bool {
        match self {
            Self::Number(least, most) => value
                .as_integer()
                .is_some_and(|number| (least..=most).contains(&number)),
            Self::Truth => value.is_bool(),
            Self::Names => value
                .as_array()
                .is_some_and(|names| names.iter().all(|name| Self::Name.admits(name))),
            _ => value.as_str().is_some_and(|text| self.admits_text(text)),
        }
    }

    fn admits_text(self, text: &str) -> bool {
        match self {
            Self::Number(..) | Self::Truth | Self::Names => false,
            Self::Name => !text.trim().is_empty(),
            Self::OneOf(words) => words.contains(&text),
            Self::Address(kind) => kind.admits(text),
            Self::IpAddress => text.parse::<IpAddr>().is_ok(),
            Self::Folder => Path::new(text).is_absolute(),
            Self::Zone => is_zone(text),
            Self::Span(least, most) => minutes(text)
                .is_some_and(|time| minutes(least) <= Some(time) && Some(time) <= minutes(most)),
            Self::Currency => text.len() == 3 && text.chars().all(|one| one.is_ascii_uppercase()),
            Self::Price => is_price(text),
            Self::Amount => is_price(text) && text.contains(|one| matches!(one, '1'..='9')),
        }
    }
}

impl Address {
    fn admits(self, text: &str) -> bool {
        parts(text).is_some_and(|parts| {
            let is_admitted = parts.is_https || (parts.host == "localhost" && parts.has_port);
            match self {
                Self::Own => is_admitted && parts.path.is_empty(),
                Self::Issuer => is_admitted,
                Self::Https => parts.is_https,
                Self::Any => true,
            }
        })
    }
}

/// Only its form: whether the zone exists is not known here.
fn is_zone(text: &str) -> bool {
    let is_letter = |one: char| one.is_ascii_alphanumeric() || matches!(one, '_' | '-' | '+');
    let is_name = |name: &str| {
        name.starts_with(|one: char| one.is_ascii_alphabetic()) && name.chars().all(is_letter)
    };
    text == "UTC" || (text.contains('/') && text.split('/').all(is_name))
}

fn minutes(text: &str) -> Option<u64> {
    let (number, unit) = [('m', 1), ('h', 60), ('d', 24 * 60)]
        .iter()
        .find_map(|(letter, minutes)| Some((text.strip_suffix(*letter)?, *minutes)))?;
    let is_number = number.chars().all(|one| one.is_ascii_digit());
    let number: u64 = number.parse().ok().filter(|_| is_number)?;
    number.checked_mul(unit)
}

fn is_price(text: &str) -> bool {
    Figure::admits(text) && !text.starts_with('-')
}
