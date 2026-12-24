//! The repository is written in English (CIN-1.4).

use std::collections::BTreeSet;
use std::path::Path;

use crate::finding::Finding;
use crate::repository::Page;

/// Common words of other languages that English does not have. Three different ones in a line are not a coincidence.
const FOREIGN: [&str; 96] = [
    "el", "la", "los", "las", "una", "unos", "que", "qué", "para", "por", "con", "como", "cuando",
    "donde", "esta", "este", "esto", "está", "están", "son", "del", "más", "pero", "porque",
    "también", "sin", "sobre", "entre", "desde", "hasta", "cada", "todo", "todos", "hay", "ser",
    "tiene", "puede", "solo", "ya", "su", "sus", "se", "lo", "al", "não", "uma", "você", "são",
    "com", "mais", "isso", "dos", "das", "ao", "le", "les", "des", "une", "est", "et", "dans",
    "pour", "qui", "pas", "avec", "sur", "ce", "cette", "sont", "nous", "vous", "der", "die",
    "das", "und", "ist", "nicht", "ein", "eine", "mit", "für", "auf", "den", "dem", "wird", "sie",
    "il", "che", "di", "della", "sono", "per", "gli", "nel", "questo", "alla",
];
const ENOUGH: usize = 3;

const PAIRS_OF_QUOTES: [(char, char); 6] = [
    ('\'', '\''),
    ('"', '"'),
    ('`', '`'),
    ('“', '”'),
    ('«', '»'),
    ('‘', '’'),
];

pub(crate) fn check_language(pages: &[Page]) -> Vec<Finding> {
    let mut findings = Vec::new();
    for page in pages
        .iter()
        .filter(|page| !may_have_other_languages(&page.path))
    {
        for (number, line) in page.lines() {
            if is_foreign(&without_quotes(line)) {
                findings.push(Finding::new(
                    "CIN-1.4",
                    format!("{}:{number}", page.path),
                    "it is not in English, and it is not a catalog, an exam or an example between quotes",
                ));
            }
        }
    }
    findings
}

/// The catalogs, the exams, the sketches with their exact texts, and the half in Spanish of what has two.
fn may_have_other_languages(path: &str) -> bool {
    let in_spanish = |part: &str| Path::new(part).file_stem().is_some_and(|stem| stem == "es");
    path == "spec/reference/texts.md"
        || path.starts_with("exams/")
        || path.starts_with("spec/doors/sketches/")
        || path.split('/').any(in_spanish)
}

fn is_foreign(line: &str) -> bool {
    let words: BTreeSet<String> = line
        .split(|one: char| !one.is_alphabetic())
        .map(str::to_lowercase)
        .filter(|word| FOREIGN.contains(&word.as_str()))
        .collect();
    words.len() >= ENOUGH || line.chars().any(is_not_of_english)
}

/// A letter with an accent, one of another alphabet but the Greek of the formulas and the sign of micro, or a sign of
/// Spanish.
fn is_not_of_english(letter: char) -> bool {
    let greek = matches!(letter, '\u{b5}' | '\u{0370}'..='\u{03ff}');
    matches!(letter, '¿' | '¡') || (letter.is_alphabetic() && !letter.is_ascii() && !greek)
}

/// The line without what is between quotes. A quote that does not close in the line closes nothing.
fn without_quotes(line: &str) -> String {
    let mut outside = String::new();
    let mut rest = line;
    while let Some(first) = rest.chars().next() {
        let after = rest.strip_prefix(first).unwrap_or_default();
        let close = PAIRS_OF_QUOTES.iter().find(|(open, _)| *open == first);
        // After a letter it is an apostrophe.
        let apostrophe = first == '\'' && outside.ends_with(char::is_alphanumeric);
        let close = close.filter(|_| !apostrophe);
        let quoted = close.and_then(|(_, close)| after.split_once(*close));
        rest = if let Some((_, after)) = quoted {
            outside.push(' ');
            after
        } else {
            outside.push(first);
            after
        };
    }
    outside
}
