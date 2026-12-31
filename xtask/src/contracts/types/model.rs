//! What a schema says, in the few forms that the schemas of this repository use. A word that is not one of them is a
//! problem and not something that is passed over: the types would admit what the schema refuses.

mod reader;

use super::super::Schema;
use crate::problem::Problem;
use reader::Reader;

/// The only one in which the schemas are written. In another, the same words say other things.
const DRAFT: &str = "https://json-schema.org/draft/2020-12/schema";

/// A whole contract.
pub(super) struct Model {
    /// The name of its contract, as `nucifraga.error`.
    pub(super) contract: String,
    pub(super) major: u64,
    pub(super) title: String,
    /// What it is, in a sentence or two.
    pub(super) about: String,
    pub(super) fields: Vec<Field>,
}

/// A member of an object.
#[derive(Eq, PartialEq)]
pub(super) struct Field {
    pub(super) name: String,
    pub(super) about: Option<String>,
    pub(super) presence: Presence,
    pub(super) form: Form,
    /// The fields that are there only if this one is.
    pub(super) with: Vec<Field>,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Presence {
    Required,
    Optional,
}

/// What a value may be.
#[derive(Eq, PartialEq)]
pub(super) enum Form {
    Constant(String),
    Words(Vec<String>),
    Text {
        pattern: Option<String>,
        least: u64,
        most: u64,
    },
    Number {
        least: i64,
        most: i64,
    },
    List {
        item: Box<Form>,
        least: u64,
        most: u64,
        repeats: Repeats,
    },
    /// A closed object.
    Object(Vec<Field>),
    /// Any object that does not have all of these names.
    Open(Vec<String>),
    Nullable(Box<Form>),
    /// One of two objects.
    Either(Box<[Form; 2]>),
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Repeats {
    Admitted,
    Refused,
}

impl Model {
    /// It fails, with its place, on what the types could not say.
    pub(super) fn read(schema: &Schema) -> Result<Self, Problem> {
        let mut root = Reader::root(&schema.path, &schema.content)?;
        if root.text("$schema")?.as_deref() != Some(DRAFT) {
            return Err(root.problem(format!("its `$schema` is not {DRAFT} (CON-1.1)")));
        }
        let title = root
            .text("title")?
            .ok_or_else(|| root.problem("it has no title"))?;
        let about = root.text("description")?;
        let Form::Object(fields) = root.form()? else {
            return Err(root.problem("a contract is a closed object"));
        };
        let model = Self {
            contract: schema.contract.clone(),
            major: schema.major,
            about: about.map_or(format!("{title}."), |about| format!("{title}. {about}")),
            title,
            fields,
        };
        if !model.agrees_with_its_file() {
            let reason = format!(
                "its `contract` and its `contract_version` say {}, version {}, as its file (CON-1.1)",
                model.contract, model.major
            );
            return Err(root.problem(reason));
        }
        Ok(model)
    }

    /// Whether its documents say their contract, and so have a hash (FMT-2.1).
    pub(super) fn says_its_contract(&self) -> bool {
        self.named().is_some()
    }

    fn named(&self) -> Option<&str> {
        match &self.field("contract")?.form {
            Form::Constant(name) => Some(name),
            _ => Some(""),
        }
    }

    /// Whether its documents say the name and the major version of its file, or none of the two.
    fn agrees_with_its_file(&self) -> bool {
        match (self.named(), self.field("contract_version")) {
            (None, None) => true,
            (Some(name), Some(version)) => {
                let release = super::names::release(self.major);
                let says_it = matches!(&version.form, Form::Text { pattern: Some(pattern), .. } if *pattern == release);
                name == self.contract && says_it && version.presence == Presence::Required
            }
            _ => false,
        }
    }

    fn field(&self, name: &str) -> Option<&Field> {
        self.fields.iter().find(|field| field.name == name)
    }

    /// Its own name, without that of whoever publishes it.
    fn name(&self) -> &str {
        let name = self.contract.rsplit_once('.');
        name.map_or(self.contract.as_str(), |(_, name)| name)
    }

    /// The name of its type, as `StoredEvent`.
    pub(super) fn type_name(&self) -> String {
        super::names::pascal(self.name())
    }

    /// The module of its types. Two major versions live side by side (CON-1.4).
    pub(super) fn module(&self) -> String {
        format!("{}_{}", self.name(), self.major)
    }
}
