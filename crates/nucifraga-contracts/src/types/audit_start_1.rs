//! Written by `cargo xtask types` from `contracts/schemas/`. Not edited by hand (CON-1.3).

use crate::{Contract, Json, Refusal, Shape, Text, fields::Fields, fields::Members, form};

/// The start of a chain. FMT-4.1. It is the body of the first event of the chain, and its hash is the `previous` of that event.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuditStart {
    /// `contract_version`.
    pub contract_version: Text<form::Release<1>, 0, 40>,
    /// `installation`.
    pub installation: Text<form::Uuid, 0, 200>,
    /// `replica`.
    pub replica: Text<form::Identifier, 0, 200>,
    /// That of the last seal known (FMT-2.6). null: there was none.
    pub seal: Option<Text<form::Digest, 0, 200>>,
}

impl Shape for AuditStart {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        fields.constant("contract", "nucifraga.audit_start")?;
        let contract_version = fields.required("contract_version")?;
        let installation = fields.required("installation")?;
        let replica = fields.required("replica")?;
        let seal = fields.required("seal")?;
        fields.end()?;
        Ok(Self {
            contract_version,
            installation,
            replica,
            seal,
        })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.constant("contract", "nucifraga.audit_start");
        members.add("contract_version", Some(&self.contract_version));
        members.add("installation", Some(&self.installation));
        members.add("replica", Some(&self.replica));
        members.add("seal", Some(&self.seal));
        members.json()
    }
}

impl Contract for AuditStart {
    const NAME: &'static str = "nucifraga.audit_start";
    const MAJOR: u64 = 1;
}
