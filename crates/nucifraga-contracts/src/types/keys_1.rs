//! Written by `cargo xtask types` from `contracts/schemas/`. Not edited by hand (CON-1.3).

use crate::{Contract, Json, List, Refusal, Shape, Text, fields::Fields, fields::Members, form};

/// The public keys that sign the seals. FMT-2.2. It is also a JWK Set (RFC 7517). The newest one goes first.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Keys {
    /// `contract_version`.
    pub contract_version: Text<form::Release<1>, 0, 40>,
    /// `keys`.
    pub keys: List<KeysKey, 0, 1000>,
}

impl Shape for Keys {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        fields.constant("contract", "nucifraga.keys")?;
        let contract_version = fields.required("contract_version")?;
        let keys = fields.required("keys")?;
        fields.end()?;
        Ok(Self {
            contract_version,
            keys,
        })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.constant("contract", "nucifraga.keys");
        members.add("contract_version", Some(&self.contract_version));
        members.add("keys", Some(&self.keys));
        members.json()
    }
}

/// An object of the contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KeysKey {
    /// The instant of the first seal that it signed.
    pub from: Text<form::Moment, 0, 200>,
    /// `kid`.
    pub kid: Text<form::Bytes<32>, 0, 43>,
    /// The instant in which another one began. null: it is the one in use.
    pub until: Option<Text<form::Moment, 0, 200>>,
    /// `x`.
    pub x: Text<form::Bytes<32>, 0, 43>,
}

impl Shape for KeysKey {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        fields.constant("alg", "Ed25519")?;
        fields.constant("crv", "Ed25519")?;
        let from = fields.required("from")?;
        let kid = fields.required("kid")?;
        fields.constant("kty", "OKP")?;
        let until = fields.required("until")?;
        fields.constant("use", "sig")?;
        let x = fields.required("x")?;
        fields.end()?;
        Ok(Self {
            from,
            kid,
            until,
            x,
        })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.constant("alg", "Ed25519");
        members.constant("crv", "Ed25519");
        members.add("from", Some(&self.from));
        members.add("kid", Some(&self.kid));
        members.constant("kty", "OKP");
        members.add("until", Some(&self.until));
        members.constant("use", "sig");
        members.add("x", Some(&self.x));
        members.json()
    }
}

impl Contract for Keys {
    const NAME: &'static str = "nucifraga.keys";
    const MAJOR: u64 = 1;
}
