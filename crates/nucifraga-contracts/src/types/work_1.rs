//! Written by `cargo xtask types` from `contracts/schemas/`. Not edited by hand (CON-1.3).

use crate::{
    Contract, DistinctList, Json, Refusal, Shape, Text, Word, fields::Fields, fields::Members, form,
};

/// What is done by one replica at a time. STO-1.13. The body of an event of `work`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Work {
    /// `contract_version`.
    pub contract_version: Text<form::Release<1>, 0, 40>,
    /// In the end of `check`, the first ones of what is damaged.
    pub found: DistinctList<Text<form::StoragePath, 0, 300>, 0, 1000>,
    /// `state`.
    pub state: WorkState,
}

impl Shape for Work {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        fields.constant("contract", "nucifraga.work")?;
        let contract_version = fields.required("contract_version")?;
        let found = fields.required("found")?;
        let state = fields.required("state")?;
        fields.end()?;
        Ok(Self {
            contract_version,
            found,
            state,
        })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.constant("contract", "nucifraga.work");
        members.add("contract_version", Some(&self.contract_version));
        members.add("found", Some(&self.found));
        members.add("state", Some(&self.state));
        members.json()
    }
}

/// One of these words.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum WorkState {
    /// `begun`.
    Begun,
    /// `ended`.
    Ended,
}

impl Word for WorkState {
    const ALL: &'static [Self] = &[Self::Begun, Self::Ended];

    fn word(self) -> &'static str {
        match self {
            Self::Begun => "begun",
            Self::Ended => "ended",
        }
    }
}

impl Contract for Work {
    const NAME: &'static str = "nucifraga.work";
    const MAJOR: u64 = 1;
}
