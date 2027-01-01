//! Written by `cargo xtask types` from `contracts/schemas/`. Not edited by hand (CON-1.3).

use crate::{Contract, Json, Refusal, Shape, Text, Whole, fields::Fields, fields::Members, form};

/// A restore. STO-4.7, FMT-4.8. It goes inside the first seal after it, which signs it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Restore {
    /// What `backup.sha256` of the backup says.
    pub backup: Option<Text<form::Digest, 0, 200>>,
    /// `backup_at`.
    pub backup_at: Option<Text<form::Moment, 0, 200>>,
    /// `contract_version`.
    pub contract_version: Text<form::Release<1>, 0, 40>,
    /// What was asked of `restore`. joined: the outside place answered again after a restore that found it silent. none: nobody restored, and what there was is behind what is outside, so it was cut or put back by hand (STO-4.7).
    pub order: crate::types::shared::RestoreOrder,
    /// The end outside that it joins: the greatest that this line had not reached. null: it was not seen, or there was none.
    pub outside: Option<RestoreOutside>,
    /// read: it answered, and no end outside is left to join. some: it answered, and there are others. silent: it did not answer. none: none is configured.
    pub place: crate::types::shared::RestorePlace,
    /// The record that the command left. null: there is none.
    pub record: Option<RestoreRecord>,
}

impl Shape for Restore {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let backup = fields.required("backup")?;
        let backup_at = fields.required("backup_at")?;
        fields.constant("contract", "nucifraga.restore")?;
        let contract_version = fields.required("contract_version")?;
        let order = fields.required("order")?;
        let outside = fields.required("outside")?;
        let place = fields.required("place")?;
        let record = fields.required("record")?;
        fields.end()?;
        Ok(Self {
            backup,
            backup_at,
            contract_version,
            order,
            outside,
            place,
            record,
        })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.add("backup", Some(&self.backup));
        members.add("backup_at", Some(&self.backup_at));
        members.constant("contract", "nucifraga.restore");
        members.add("contract_version", Some(&self.contract_version));
        members.add("order", Some(&self.order));
        members.add("outside", Some(&self.outside));
        members.add("place", Some(&self.place));
        members.add("record", Some(&self.record));
        members.json()
    }
}

/// An object of the contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RestoreOutside {
    /// `at`.
    pub at: Text<form::Moment, 0, 200>,
    /// `hash`.
    pub hash: Text<form::Digest, 0, 200>,
    /// `number`.
    pub number: Whole<1, 9007199254740991>,
}

impl Shape for RestoreOutside {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let at = fields.required("at")?;
        let hash = fields.required("hash")?;
        let number = fields.required("number")?;
        fields.end()?;
        Ok(Self { at, hash, number })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.add("at", Some(&self.at));
        members.add("hash", Some(&self.hash));
        members.add("number", Some(&self.number));
        members.json()
    }
}

/// An object of the contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RestoreRecord {
    /// `hash`.
    pub hash: Text<form::Digest, 0, 200>,
    /// `n`.
    pub n: Whole<1, 9007199254740991>,
    /// `replica`.
    pub replica: Text<form::Identifier, 0, 200>,
}

impl Shape for RestoreRecord {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let hash = fields.required("hash")?;
        let n = fields.required("n")?;
        let replica = fields.required("replica")?;
        fields.end()?;
        Ok(Self { hash, n, replica })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.add("hash", Some(&self.hash));
        members.add("n", Some(&self.n));
        members.add("replica", Some(&self.replica));
        members.json()
    }
}

impl Contract for Restore {
    const NAME: &'static str = "nucifraga.restore";
    const MAJOR: u64 = 1;
}
