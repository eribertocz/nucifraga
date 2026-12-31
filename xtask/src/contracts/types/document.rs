//! The types of one contract.

mod object;

use super::code::Code;
use super::model::{Form, Model, Repeats};
use super::shared::Shared;
use super::{names, parts};
use crate::problem::Problem;

/// `models` are those of every contract, because one may go whole inside another.
pub(super) fn code(model: &Model, models: &[Model], shared: &Shared) -> Result<Code, Problem> {
    let name = model.type_name();
    let mut writer = Writer {
        contract: &model.contract,
        major: model.major,
        models,
        shared,
        definitions: Vec::new(),
    };
    writer.object(&name, &model.about, &model.fields)?;
    if model.says_its_contract() {
        writer.definitions.push(format!(
            "impl Contract for {name} {{
    const NAME: &'static str = \"{}\";
    const MAJOR: u64 = {};
}}",
            model.contract, model.major
        ));
    }
    Ok(Code {
        about: format!(
            "{}: `{}`, version {}.",
            model.title, model.contract, model.major
        ),
        definitions: writer.definitions,
    })
}

struct Writer<'a> {
    contract: &'a str,
    major: u64,
    models: &'a [Model],
    shared: &'a Shared,
    definitions: Vec<String>,
}

impl Writer<'_> {
    /// The type of a value, after writing the definitions that it needs with this name.
    fn type_of(&mut self, form: &Form, name: &str) -> Result<String, Problem> {
        Ok(match form {
            Form::Constant(_) => return Err(self.problem(name, "only a field is a constant")),
            Form::Text {
                pattern,
                least,
                most,
            } => {
                let form = match pattern.as_deref() {
                    None => "Free".to_owned(),
                    Some(pattern) => names::form(pattern, self.major).ok_or_else(|| {
                        self.problem(name, &format!("no form of the code has `{pattern}`"))
                    })?,
                };
                format!("Text<form::{form}, {least}, {most}>")
            }
            Form::Number { least, most } => format!("Whole<{least}, {most}>"),
            Form::List {
                item,
                least,
                most,
                repeats,
            } => {
                let list = match repeats {
                    Repeats::Admitted => "List",
                    Repeats::Refused => "DistinctList",
                };
                let item = self.type_of(item, names::singular(name))?;
                format!("{list}<{item}, {least}, {most}>")
            }
            Form::Nullable(inner) => format!("Option<{}>", self.type_of(inner, name)?),
            Form::Words(words) => match self.shared.name_of(words) {
                Some(shared) => format!("crate::types::shared::{shared}"),
                None => self.define(name, parts::words(name, "One of these words.", words)),
            },
            Form::Object(fields) => {
                let whole = self.models.iter().find(|model| model.fields == *fields);
                if let Some(whole) = whole {
                    let (module, name) = (whole.module(), whole.type_name());
                    return Ok(format!("crate::types::{module}::{name}"));
                }
                self.object(name, "An object of the contract.", fields)?;
                name.to_owned()
            }
            Form::Open(names) => self.define(name, parts::open(name, names)),
            Form::Either(forms) => self.either(name, forms)?,
        })
    }

    fn define(&mut self, name: &str, definition: String) -> String {
        self.definitions.push(definition);
        name.to_owned()
    }

    fn either(&mut self, name: &str, forms: &[Form; 2]) -> Result<String, Problem> {
        let sides =
            names::sides(name).ok_or_else(|| self.problem(name, "its two sides have no name"))?;
        let mut types = Vec::new();
        for (side, form) in sides.iter().zip(forms) {
            types.push(self.type_of(form, &format!("{name}{side}"))?);
        }
        Ok(self.define(name, parts::either(name, sides, &types)))
    }

    fn problem(&self, name: &str, reason: &str) -> Problem {
        Problem::new(format!("{}, `{name}`", self.contract), reason)
    }
}
