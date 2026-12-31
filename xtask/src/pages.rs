//! What is checked in every text of the repository, and the pages that have to exist.

mod catalogs;
mod citations;
mod language;
mod links;
mod names;
mod required;
mod secrets;
mod texts;

pub(crate) use catalogs::check_catalogs;
pub(crate) use citations::{check_citations, cited, defined_rules};
pub(crate) use language::check_language;
pub(crate) use links::check_links;
pub(crate) use names::check_names;
pub(crate) use required::check_required;
pub(crate) use secrets::{check_secrets, check_secrets_of_history};
pub(crate) use texts::{compare_texts, missing_texts};

#[cfg(test)]
mod tests;
