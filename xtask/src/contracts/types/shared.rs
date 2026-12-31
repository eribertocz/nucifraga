//! The lists of words that more than one contract has: in the code they are one type, so that what one document says
//! can be written in another.

use super::code::Code;
use super::model::{Field, Form, Model};
use super::{names, parts};
use crate::problem::Problem;

pub(super) struct Shared(Vec<(&'static str, Vec<String>)>);

impl Shared {
    /// It fails if one has no name, or if two have the same.
    pub(super) fn among(models: &[Model]) -> Result<Self, Problem> {
        let mut seen: Vec<&Vec<String>> = Vec::new();
        let mut shared: Vec<(&'static str, Vec<String>)> = Vec::new();
        for (field, words) in models.iter().flat_map(|model| of_fields(&model.fields)) {
            if !seen.contains(&words) {
                seen.push(words);
            } else if !shared.iter().any(|(_, known)| known == words) {
                let problem = |reason| Problem::new(format!("the words of `{field}`"), reason);
                let name = names::shared(field, words)
                    .ok_or_else(|| problem("two contracts have them, and they have no name"))?;
                if shared.iter().any(|(known, _)| *known == name) {
                    return Err(problem("their name is already that of others"));
                }
                shared.push((name, words.clone()));
            }
        }
        shared.sort();
        Ok(Self(shared))
    }

    pub(super) fn name_of(&self, words: &[String]) -> Option<&'static str> {
        let known = self.0.iter().find(|(_, known)| known == words);
        known.map(|(name, _)| *name)
    }

    pub(super) fn code(&self) -> Code {
        let definitions = self.0.iter().map(|(name, words)| {
            parts::words(name, "A list of words that several contracts have.", words)
        });
        Code {
            about: "What several contracts say in the same way.".to_owned(),
            definitions: definitions.collect(),
        }
    }
}

/// Every list of words, with the name of its field, at any depth.
fn of_fields(fields: &[Field]) -> Vec<(&str, &Vec<String>)> {
    let inner = fields.iter().flat_map(|field| {
        let mut found = of_form(&field.name, &field.form);
        found.extend(of_fields(&field.with));
        found
    });
    inner.collect()
}

fn of_form<'a>(field: &'a str, form: &'a Form) -> Vec<(&'a str, &'a Vec<String>)> {
    match form {
        Form::Words(words) => vec![(field, words)],
        Form::Object(fields) => of_fields(fields),
        Form::List { item, .. } => of_form(field, item),
        Form::Nullable(inner) => of_form(field, inner),
        Form::Either(sides) => sides.iter().flat_map(|side| of_form(field, side)).collect(),
        Form::Constant(_) | Form::Text { .. } | Form::Number { .. } | Form::Open(_) => Vec::new(),
    }
}
