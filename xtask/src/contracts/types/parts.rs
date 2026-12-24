//! The definitions that are not a closed object.

use super::names::pascal;

const DERIVED: &str = "#[derive(Clone, Debug, Eq, PartialEq)]";

/// One of a closed list of words.
pub(super) fn words(name: &str, about: &str, words: &[String]) -> String {
    let each = |written: &dyn Fn(&str, &str) -> String| {
        let lines = words.iter().map(|word| written(word, &pascal(word)));
        lines.collect::<String>()
    };
    let variants = each(&|word, variant| format!("/// `{word}`.\n{variant},\n"));
    let all = each(&|_, variant| format!("Self::{variant},"));
    let arms = each(&|word, variant| format!("Self::{variant} => {word:?},\n"));
    format!(
        "/// {about}
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum {name} {{ {variants} }}

impl Word for {name} {{
    const ALL: &'static [Self] = &[{all}];

    fn word(self) -> &'static str {{ match self {{ {arms} }} }}
}}"
    )
}

/// An object of which only is known that it does not have all of these names.
pub(super) fn open(name: &str, names: &[String]) -> String {
    let quoted: Vec<String> = names.iter().map(|name| format!("`{name}`")).collect();
    let quoted = quoted.join(" and ");
    let has: Vec<String> = names
        .iter()
        .map(|name| format!("object.get(\"{name}\").is_some()"))
        .collect();
    let has = has.join(" && ");
    format!(
        "/// Any object that does not have {quoted} together.
{DERIVED}
pub struct {name}(Object);

impl {name} {{
    /// # Errors
    ///
    /// It has {quoted}, or it is deeper than FMT-1.5 admits.
    pub fn new(object: Object) -> Result<Self, Refusal> {{
        if object.is_too_deep() {{ Err(Refusal::NotJson) }}
        else if {has} {{ Err(Refusal::here(\"not\")) }}
        else {{ Ok(Self(object)) }}
    }}

    /// What it holds.
    pub fn object(&self) -> &Object {{ &self.0 }}
}}

impl Shape for {name} {{
    fn from_json(json: Json) -> Result<Self, Refusal> {{
        match json {{
            Json::Object(object) => Self::new(object),
            _ => Err(Refusal::here(\"type\")),
        }}
    }}

    fn to_json(&self) -> Json {{ Json::Object(self.0.clone()) }}
}}"
    )
}

/// One of two objects, and never one that could be both.
pub(super) fn either(name: &str, sides: [&str; 2], types: &[String]) -> String {
    let [first, second] = sides;
    let variants: String = sides
        .iter()
        .zip(types)
        .map(|(side, of)| format!("/// `{of}`.\n{side}({of}),\n"))
        .collect();
    format!(
        "/// One of two objects.
{DERIVED}
pub enum {name} {{ {variants} }}

impl Shape for {name} {{
    fn from_json(json: Json) -> Result<Self, Refusal> {{
        match (Shape::from_json(json.clone()), Shape::from_json(json)) {{
            (Ok(side), Err(_)) => Ok(Self::{first}(side)),
            (Err(_), Ok(side)) => Ok(Self::{second}(side)),
            _ => Err(Refusal::here(\"oneOf\")),
        }}
    }}

    fn to_json(&self) -> Json {{
        match self {{
            Self::{first}(side) => side.to_json(),
            Self::{second}(side) => side.to_json(),
        }}
    }}
}}"
    )
}
