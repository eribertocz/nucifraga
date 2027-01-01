//! Written by `cargo xtask types` from `contracts/schemas/`. Not edited by hand (CON-1.3).

use crate::{
    Contract, Json, List, Refusal, Shape, Text, Whole, fields::Fields, fields::Members, form,
};

/// A part of the list of heads. FMT-4.3. `lines` is in the order of the bytes of `kind` and then of `id`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Heads {
    /// `contract_version`.
    pub contract_version: Text<form::Release<1>, 0, 40>,
    /// `lines`.
    pub lines: List<HeadsLine, 1, 1000000>,
    /// `part`.
    pub part: Text<form::TwoDigits, 0, 2>,
}

impl Shape for Heads {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        fields.constant("contract", "nucifraga.heads")?;
        let contract_version = fields.required("contract_version")?;
        let lines = fields.required("lines")?;
        let part = fields.required("part")?;
        fields.end()?;
        Ok(Self {
            contract_version,
            lines,
            part,
        })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.constant("contract", "nucifraga.heads");
        members.add("contract_version", Some(&self.contract_version));
        members.add("lines", Some(&self.lines));
        members.add("part", Some(&self.part));
        members.json()
    }
}

/// An object of the contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HeadsLine {
    /// The first event that there is: 1, unless its beginning expired (FMT-4.4).
    pub first: Whole<1, 9007199254740991>,
    /// `hash`.
    pub hash: Text<form::Digest, 0, 200>,
    /// `id`.
    pub id: Text<form::Identifier, 0, 200>,
    /// `kind`.
    pub kind: crate::types::shared::HeadKind,
    /// `n`.
    pub n: Whole<1, 9007199254740991>,
}

impl Shape for HeadsLine {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let first = fields.required("first")?;
        let hash = fields.required("hash")?;
        let id = fields.required("id")?;
        let kind = fields.required("kind")?;
        let n = fields.required("n")?;
        fields.end()?;
        Ok(Self {
            first,
            hash,
            id,
            kind,
            n,
        })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.add("first", Some(&self.first));
        members.add("hash", Some(&self.hash));
        members.add("id", Some(&self.id));
        members.add("kind", Some(&self.kind));
        members.add("n", Some(&self.n));
        members.json()
    }
}

impl Contract for Heads {
    const NAME: &'static str = "nucifraga.heads";
    const MAJOR: u64 = 1;
}
