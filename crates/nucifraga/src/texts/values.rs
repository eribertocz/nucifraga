//! What fills the braces of a text (TXT-1.5).

use nucifraga_contracts::UtcInstant;

use super::{Catalog, Language};
use crate::broken::Broken;

/// Beyond this many characters, a value is cut.
const MOST: usize = 100;
/// What stays of its beginning and of its end, with `…` between them.
const FIRST: usize = 60;
const LAST: usize = 39;

/// From the smallest one, each 1,024 times the one before.
const UNITS: [&str; 3] = ["KiB", "MiB", "GiB"];

/// What goes in the place of a word between braces.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Value {
    /// What somebody wrote, which is shortened.
    Written(String),
    /// What the program says, which is never cut.
    Whole(String),
    /// The key of another text of the catalog.
    Text(String),
    /// A minute, in UTC.
    Date(UtcInstant),
    /// So many bytes.
    Size(u64),
    /// Nothing: the sentence is left out.
    Nothing,
}

impl Value {
    pub(super) fn written(&self, catalog: &Catalog) -> Result<String, Broken> {
        Ok(match self {
            Self::Written(text) => shortened(text),
            Self::Whole(text) => text.clone(),
            Self::Text(key) => catalog.text(key)?.to_owned(),
            Self::Date(instant) => minute(instant),
            Self::Size(bytes) => size(*bytes, catalog.language),
            Self::Nothing => String::new(),
        })
    }
}

/// A text of somebody with its control characters as their numbers and, if it is long, only its beginning and its end.
pub fn shortened(text: &str) -> String {
    let mut shown = String::new();
    for one in text.chars() {
        if one.is_control() {
            shown.push_str(&format!("U+{:04X}", u32::from(one)));
        } else {
            shown.push(one);
        }
    }
    let length = shown.chars().count();
    if length <= MOST {
        return shown;
    }
    let first = shown.chars().take(FIRST);
    let last = shown.chars().skip(length.saturating_sub(LAST));
    first.chain(['…']).chain(last).collect()
}

/// `2026-12-23 10:00 UTC`.
fn minute(instant: &UtcInstant) -> String {
    let (day, hour) = instant.as_str().split_once('T').unwrap_or_default();
    let minutes: String = hour.chars().take("10:00".len()).collect();
    format!("{day} {minutes} UTC")
}

/// With one decimal, in the largest unit of which there is one.
fn size(bytes: u64, language: Language) -> String {
    let point = match language {
        Language::English => '.',
        Language::Spanish => ',',
    };
    let mut tenths = rounded(u128::from(bytes).saturating_mul(10));
    let mut unit = UNITS[0];
    for larger in &UNITS[1..] {
        if tenths < 10_240 {
            break;
        }
        tenths = rounded(tenths);
        unit = larger;
    }
    format!("{}{point}{} {unit}", tenths / 10, tenths % 10)
}

/// The 1,024th part, to the nearest one.
fn rounded(amount: u128) -> u128 {
    amount.saturating_add(512) / 1_024
}
