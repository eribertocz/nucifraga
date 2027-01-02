//! Written by `cargo xtask types` from `contracts/schemas/`. Not edited by hand (CON-1.3).

use crate::{Contract, Json, Refusal, Shape, Text, Whole, fields::Fields, fields::Members, form};

/// What remains of what expired of a chain. FMT-4.4. It says where the chain begins; what proves it is the seal.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuditCheckpoint {
    /// `at`.
    pub at: Text<form::Moment, 0, 200>,
    /// `contract_version`.
    pub contract_version: Text<form::Release<1>, 0, 40>,
    /// The hash of that record, which the next one names in `previous`.
    pub hash: Text<form::Digest, 0, 200>,
    /// `installation`.
    pub installation: Text<form::Uuid, 0, 200>,
    /// The number of the last record deleted.
    pub n: Whole<1, 9007199254740991>,
    /// `replica`.
    pub replica: Text<form::Identifier, 0, 200>,
}

impl Shape for AuditCheckpoint {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let at = fields.required("at")?;
        fields.constant("contract", "nucifraga.audit_checkpoint")?;
        let contract_version = fields.required("contract_version")?;
        let hash = fields.required("hash")?;
        let installation = fields.required("installation")?;
        let n = fields.required("n")?;
        let replica = fields.required("replica")?;
        fields.end()?;
        Ok(Self {
            at,
            contract_version,
            hash,
            installation,
            n,
            replica,
        })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.add("at", Some(&self.at));
        members.constant("contract", "nucifraga.audit_checkpoint");
        members.add("contract_version", Some(&self.contract_version));
        members.add("hash", Some(&self.hash));
        members.add("installation", Some(&self.installation));
        members.add("n", Some(&self.n));
        members.add("replica", Some(&self.replica));
        members.json()
    }
}

impl Contract for AuditCheckpoint {
    const NAME: &'static str = "nucifraga.audit_checkpoint";
    const MAJOR: u64 = 1;
}
