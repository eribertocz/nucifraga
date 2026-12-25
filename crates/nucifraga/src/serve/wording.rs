//! The texts of what the door answers (TXT-1.1).

use nucifraga_api::{LARGEST_BODY, Texts, Told};
use nucifraga_contracts::{Code, Identifier, Word};

use crate::broken::Broken;
use crate::texts::{Catalog, Language, Value};

/// The catalogs, and the language of whoever is not known.
pub(super) struct Wording {
    english: Catalog,
    spanish: Catalog,
    /// That of the configuration, which without one is that of the browser (CFG-2).
    configured: Option<Language>,
    /// That of whoever does not say one that we have.
    system: Language,
}

impl Wording {
    /// # Errors
    ///
    /// A catalog that the program carries is broken.
    pub(super) fn new(configured: Option<Language>, system: Language) -> Result<Self, Broken> {
        Ok(Self {
            english: Catalog::of(Language::English)?,
            spanish: Catalog::of(Language::Spanish)?,
            configured,
            system,
        })
    }

    fn catalog(&self, languages: Option<&str>) -> &Catalog {
        let asked = || languages.and_then(first_known);
        match self.configured.or_else(asked).unwrap_or(self.system) {
            Language::English => &self.english,
            Language::Spanish => &self.spanish,
        }
    }
}

impl Texts for Wording {
    fn told(&self, code: Code, request: &Identifier, languages: Option<&str>) -> Option<Told> {
        let catalog = self.catalog(languages);
        let values = [
            ("request", Value::Whole(request.as_str().to_owned())),
            ("limit", Value::Size(LARGEST_BODY)),
        ];
        let key = code.word().to_lowercase();
        let part = |part: &str| catalog.fill(&format!("{key}.{part}"), &values).ok();
        Some(Told {
            message: part("happened")?,
            did_not_happen: part("not_done")?,
            what_to_do: part("next")?,
        })
    }
}

/// Of the languages of `Accept-Language`, as `es-MX, en;q=0.8`, the one that we have and is wanted the most. Of two wanted the
/// same, the first one.
fn first_known(languages: &str) -> Option<Language> {
    let wanted = languages.split(',').filter_map(|one| {
        let (name, weight) = one.split_once(';').unwrap_or((one, "q=1"));
        let name = name.trim().split('-').next()?;
        let mut known = Language::ALL.iter();
        let language = known.find(|known| name.eq_ignore_ascii_case(known.word()))?;
        let weight = weight.trim().strip_prefix("q=")?;
        thousandths(weight).map(|weight| (weight, *language))
    });
    let wanted = wanted.filter(|(weight, _)| *weight > 0);
    // Of several, `max_by_key` gives the last one.
    let (_, language) = wanted
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .max_by_key(|(weight, _)| *weight)?;
    Some(language)
}

/// `0.8` is 800. A weight goes from 0 to 1, with three decimals at most.
fn thousandths(weight: &str) -> Option<u16> {
    let (whole, decimals) = weight.split_once('.').unwrap_or((weight, ""));
    let is_number = decimals.len() <= 3 && decimals.bytes().all(|one| one.is_ascii_digit());
    let decimals: u16 = format!("{decimals:0<3}").parse().ok()?;
    match whole {
        "0" if is_number => Some(decimals),
        "1" if is_number && decimals == 0 => Some(1_000),
        _ => None,
    }
}
