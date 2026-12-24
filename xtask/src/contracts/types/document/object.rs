//! A closed object: its type, how it is read and how it is written.

use super::super::model::{Field, Form, Presence};
use super::super::names::pascal;
use super::Writer;
use crate::problem::Problem;

/// A field of the type, with its text in each place.
#[derive(Default)]
struct Lines {
    declared: String,
    read: String,
    built: String,
    written: String,
}

impl Writer<'_> {
    pub(super) fn object(
        &mut self,
        name: &str,
        about: &str,
        fields: &[Field],
    ) -> Result<(), Problem> {
        // The object goes before what it holds.
        let place = self.definitions.len();
        let mut lines = Lines::default();
        for field in fields {
            self.field(name, field, &mut lines)?;
        }
        let Lines {
            declared,
            read,
            built,
            written,
        } = lines;
        let definition = format!(
            "/// {about}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct {name} {{ {declared} }}

impl Shape for {name} {{
    fn from_json(json: Json) -> Result<Self, Refusal> {{
        let mut fields = Fields::of(json)?;
        {read}fields.end()?;
        Ok(Self {{ {built} }})
    }}

    fn to_json(&self) -> Json {{
        let mut members = Members::default();
        {written}members.json()
    }}
}}"
        );
        self.definitions.insert(place, definition);
        Ok(())
    }

    fn field(&mut self, owner: &str, field: &Field, lines: &mut Lines) -> Result<(), Problem> {
        let name = &field.name;
        if let Form::Constant(text) = &field.form {
            if field.presence == Presence::Optional {
                return Err(self.problem(owner, &format!("the constant `{name}` is optional")));
            }
            lines.read += &format!("fields.constant(\"{name}\", \"{text}\")?;\n");
            lines.written += &format!("members.constant(\"{name}\", \"{text}\");\n");
            return Ok(());
        }
        if !field.with.is_empty() {
            return self.group(owner, field, lines);
        }
        let of = self.type_of(&field.form, &format!("{owner}{}", pascal(name)))?;
        let about = about(field);
        let (of, reads, writes) = match field.presence {
            Presence::Required => (of, "required", format!("Some(&self.{name})")),
            Presence::Optional => (
                format!("Option<{of}>"),
                "optional",
                format!("self.{name}.as_ref()"),
            ),
        };
        lines.declared += &format!("/// {about}\npub {name}: {of},\n");
        lines.read += &format!("let {name} = fields.{reads}(\"{name}\")?;\n");
        lines.built += &format!("{name}, ");
        lines.written += &format!("members.add(\"{name}\", {writes});\n");
        Ok(())
    }

    /// A field that others need: together they are one, so that none of those can be there without it.
    fn group(&mut self, owner: &str, field: &Field, lines: &mut Lines) -> Result<(), Problem> {
        let name = &field.name;
        let group = format!("{owner}{}", pascal(name));
        let of = self.type_of(&field.form, &format!("{group}{}", pascal(name)))?;
        let mut declared = format!("/// {}\npub {name}: {of},\n", about(field));
        lines.read += &format!("let {name} = fields.optional(\"{name}\")?;\n");
        lines.written +=
            &format!("members.add(\"{name}\", self.{name}.as_ref().map(|group| &group.{name}));\n");
        let mut names = vec![name.as_str()];
        for other in &field.with {
            let inner = &other.name;
            let of = self.type_of(&other.form, &format!("{owner}{}", pascal(inner)))?;
            declared += &format!("/// {}\npub {inner}: Option<{of}>,\n", about(other));
            lines.read += &format!(
                "let {inner} = fields.optional(\"{inner}\")?;
                 if {name}.is_none() && {inner}.is_some() {{ return Err(Refusal::here(\"dependentRequired\")); }}\n"
            );
            lines.written += &format!(
                "members.add(\"{inner}\", self.{name}.as_ref().and_then(|group| group.{inner}.as_ref()));\n"
            );
            names.push(inner);
        }
        lines.declared += &format!(
            "/// `{name}`, with what is there only if it is.\npub {name}: Option<{group}>,\n"
        );
        lines.built += &format!(
            "{name}: {name}.map(|{name}| {group} {{ {} }}), ",
            names.join(", ")
        );
        self.definitions.push(format!(
            "/// `{name}`, with what is there only if it is.\n#[derive(Clone, Debug, Eq, PartialEq)]\npub struct {group} {{ {declared} }}"
        ));
        Ok(())
    }
}

/// What the schema says of a field, or at least its name.
fn about(field: &Field) -> String {
    let name = || format!("`{}`.", field.name);
    field.about.clone().unwrap_or_else(name)
}
