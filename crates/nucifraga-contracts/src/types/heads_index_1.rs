//! Written by `cargo xtask types` from `contracts/schemas/`. Not edited by hand (CON-1.3).

use crate::{Contract, Json, List, Refusal, Shape, Text, fields::Fields, fields::Members, form};

/// The index of the list of heads. FMT-4.3. `parts` is in the order of `part`, and has none that is empty.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HeadsIndex {
    /// `contract_version`.
    pub contract_version: Text<form::Release<1>, 0, 40>,
    /// `parts`.
    pub parts: List<HeadsIndexPart, 0, 256>,
}

impl Shape for HeadsIndex {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        fields.constant("contract", "nucifraga.heads_index")?;
        let contract_version = fields.required("contract_version")?;
        let parts = fields.required("parts")?;
        fields.end()?;
        Ok(Self {
            contract_version,
            parts,
        })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.constant("contract", "nucifraga.heads_index");
        members.add("contract_version", Some(&self.contract_version));
        members.add("parts", Some(&self.parts));
        members.json()
    }
}

/// An object of the contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HeadsIndexPart {
    /// `blob`.
    pub blob: Text<form::Digest, 0, 200>,
    /// `hash`.
    pub hash: Text<form::Digest, 0, 200>,
    /// `part`.
    pub part: Text<form::TwoDigits, 0, 2>,
}

impl Shape for HeadsIndexPart {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let blob = fields.required("blob")?;
        let hash = fields.required("hash")?;
        let part = fields.required("part")?;
        fields.end()?;
        Ok(Self { blob, hash, part })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.add("blob", Some(&self.blob));
        members.add("hash", Some(&self.hash));
        members.add("part", Some(&self.part));
        members.json()
    }
}

impl Contract for HeadsIndex {
    const NAME: &'static str = "nucifraga.heads_index";
    const MAJOR: u64 = 1;
}
