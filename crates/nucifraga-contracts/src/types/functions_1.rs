//! Written by `cargo xtask types` from `contracts/schemas/`. Not edited by hand (CON-1.3).

use crate::{
    DistinctList, Json, List, Refusal, Shape, Text, Word, fields::Fields, fields::Members, form,
};

/// Functions that a module offers. One file for each release. It lists every function that the module offers to a person or a program.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Functions {
    /// `functions`.
    pub functions: List<FunctionsFunction, 0, 10000>,
    /// `module`.
    pub module: Text<form::ModuleName, 0, 200>,
    /// `version`.
    pub version: Text<form::Version, 0, 40>,
}

impl Shape for Functions {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        fields.constant("format", "1.0")?;
        let functions = fields.required("functions")?;
        let module = fields.required("module")?;
        let version = fields.required("version")?;
        fields.end()?;
        Ok(Self {
            functions,
            module,
            version,
        })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.constant("format", "1.0");
        members.add("functions", Some(&self.functions));
        members.add("module", Some(&self.module));
        members.add("version", Some(&self.version));
        members.json()
    }
}

/// An object of the contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FunctionsFunction {
    /// read: changes nothing. prepare: only what nobody else sees. change: anything else.
    pub effect: FunctionsFunctionEffect,
    /// Stable and never reused; unique in the file.
    pub id: Text<form::FunctionName, 0, 200>,
    /// `kind`.
    pub kind: FunctionsFunctionKind,
    /// The route with its method, the command, the tool, or the address of the screen.
    pub name: Text<form::Free, 1, 300>,
    /// All that are needed. Empty: only to be signed in, or nothing.
    pub permissions: DistinctList<Text<form::Free, 1, 300>, 0, 100>,
    /// no: only a person on the screen. yes: also a program with a token. proof: also a program, with the proof of the person for that act.
    pub programs: FunctionsFunctionPrograms,
    /// Other identifiers of this file that do the same by another way.
    pub same_as: Option<DistinctList<Text<form::Free, 0, 300>, 0, 100>>,
    /// First version of the module that has it.
    pub since: Text<form::Version, 0, 40>,
}

impl Shape for FunctionsFunction {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let effect = fields.required("effect")?;
        let id = fields.required("id")?;
        let kind = fields.required("kind")?;
        let name = fields.required("name")?;
        let permissions = fields.required("permissions")?;
        let programs = fields.required("programs")?;
        let same_as = fields.optional("same_as")?;
        let since = fields.required("since")?;
        fields.end()?;
        Ok(Self {
            effect,
            id,
            kind,
            name,
            permissions,
            programs,
            same_as,
            since,
        })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.add("effect", Some(&self.effect));
        members.add("id", Some(&self.id));
        members.add("kind", Some(&self.kind));
        members.add("name", Some(&self.name));
        members.add("permissions", Some(&self.permissions));
        members.add("programs", Some(&self.programs));
        members.add("same_as", self.same_as.as_ref());
        members.add("since", Some(&self.since));
        members.json()
    }
}

/// One of these words.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum FunctionsFunctionEffect {
    /// `read`.
    Read,
    /// `prepare`.
    Prepare,
    /// `change`.
    Change,
}

impl Word for FunctionsFunctionEffect {
    const ALL: &'static [Self] = &[Self::Read, Self::Prepare, Self::Change];

    fn word(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Prepare => "prepare",
            Self::Change => "change",
        }
    }
}

/// One of these words.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum FunctionsFunctionKind {
    /// `route`.
    Route,
    /// `command`.
    Command,
    /// `tool`.
    Tool,
    /// `screen`.
    Screen,
}

impl Word for FunctionsFunctionKind {
    const ALL: &'static [Self] = &[Self::Route, Self::Command, Self::Tool, Self::Screen];

    fn word(self) -> &'static str {
        match self {
            Self::Route => "route",
            Self::Command => "command",
            Self::Tool => "tool",
            Self::Screen => "screen",
        }
    }
}

/// One of these words.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum FunctionsFunctionPrograms {
    /// `no`.
    No,
    /// `yes`.
    Yes,
    /// `proof`.
    Proof,
}

impl Word for FunctionsFunctionPrograms {
    const ALL: &'static [Self] = &[Self::No, Self::Yes, Self::Proof];

    fn word(self) -> &'static str {
        match self {
            Self::No => "no",
            Self::Yes => "yes",
            Self::Proof => "proof",
        }
    }
}
