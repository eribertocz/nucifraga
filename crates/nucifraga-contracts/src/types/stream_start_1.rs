//! Written by `cargo xtask types` from `contracts/schemas/`. Not edited by hand (CON-1.3).

use crate::{Contract, Json, Refusal, Shape, Text, fields::Fields, fields::Members, form};

/// The start of a stream. FMT-3.3. It is never stored: its hash is the `previous` of the first event.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StreamStart {
    /// `contract_version`.
    pub contract_version: Text<form::Release<1>, 0, 40>,
    /// `id`.
    pub id: Text<form::Identifier, 0, 200>,
    /// `kind`.
    pub kind: crate::types::shared::StreamKind,
}

impl Shape for StreamStart {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        fields.constant("contract", "nucifraga.stream_start")?;
        let contract_version = fields.required("contract_version")?;
        let id = fields.required("id")?;
        let kind = fields.required("kind")?;
        fields.end()?;
        Ok(Self {
            contract_version,
            id,
            kind,
        })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.constant("contract", "nucifraga.stream_start");
        members.add("contract_version", Some(&self.contract_version));
        members.add("id", Some(&self.id));
        members.add("kind", Some(&self.kind));
        members.json()
    }
}

impl Contract for StreamStart {
    const NAME: &'static str = "nucifraga.stream_start";
    const MAJOR: u64 = 1;
}
