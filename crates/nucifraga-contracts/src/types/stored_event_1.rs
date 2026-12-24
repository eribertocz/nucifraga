//! Written by `cargo xtask types` from `contracts/schemas/`. Not edited by hand (CON-1.3).

use crate::{
    Contract, Json, Object, Refusal, Shape, Text, Whole, fields::Fields, fields::Members, form,
};

/// A stored event. FMT-3.3. The body has its own schema, by kind of stream and schema_version. Encrypted, it is only key and data (FMT-5.3).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StoredEvent {
    /// `at`.
    pub at: Text<form::Moment, 0, 200>,
    /// `body`.
    pub body: StoredEventBody,
    /// `contract_version`.
    pub contract_version: Text<form::Release<1>, 0, 40>,
    /// `kind`.
    pub kind: crate::types::shared::StreamKind,
    /// `n`.
    pub n: Whole<1, 9007199254740991>,
    /// `previous`.
    pub previous: Text<form::Digest, 0, 200>,
    /// `replica`.
    pub replica: Text<form::Identifier, 0, 200>,
    /// `schema_version`.
    pub schema_version: Whole<1, 9007199254740991>,
}

impl Shape for StoredEvent {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let at = fields.required("at")?;
        let body = fields.required("body")?;
        fields.constant("contract", "nucifraga.stored_event")?;
        let contract_version = fields.required("contract_version")?;
        let kind = fields.required("kind")?;
        let n = fields.required("n")?;
        let previous = fields.required("previous")?;
        let replica = fields.required("replica")?;
        let schema_version = fields.required("schema_version")?;
        fields.end()?;
        Ok(Self {
            at,
            body,
            contract_version,
            kind,
            n,
            previous,
            replica,
            schema_version,
        })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.add("at", Some(&self.at));
        members.add("body", Some(&self.body));
        members.constant("contract", "nucifraga.stored_event");
        members.add("contract_version", Some(&self.contract_version));
        members.add("kind", Some(&self.kind));
        members.add("n", Some(&self.n));
        members.add("previous", Some(&self.previous));
        members.add("replica", Some(&self.replica));
        members.add("schema_version", Some(&self.schema_version));
        members.json()
    }
}

/// An object of the contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StoredEventBodyEncrypted {
    /// `data`.
    pub data: Text<form::Base64url, 38, 1500000>,
    /// `key`.
    pub key: Text<form::KeyPath, 0, 200>,
}

impl Shape for StoredEventBodyEncrypted {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let data = fields.required("data")?;
        let key = fields.required("key")?;
        fields.end()?;
        Ok(Self { data, key })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.add("data", Some(&self.data));
        members.add("key", Some(&self.key));
        members.json()
    }
}

/// Any object that does not have `key` and `data` together.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StoredEventBodyClear(Object);

impl StoredEventBodyClear {
    /// # Errors
    ///
    /// It has `key` and `data`, or it is deeper than FMT-1.5 admits.
    pub fn new(object: Object) -> Result<Self, Refusal> {
        if object.is_too_deep() {
            Err(Refusal::NotJson)
        } else if object.get("key").is_some() && object.get("data").is_some() {
            Err(Refusal::here("not"))
        } else {
            Ok(Self(object))
        }
    }

    /// What it holds.
    pub fn object(&self) -> &Object {
        &self.0
    }
}

impl Shape for StoredEventBodyClear {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        match json {
            Json::Object(object) => Self::new(object),
            _ => Err(Refusal::here("type")),
        }
    }

    fn to_json(&self) -> Json {
        Json::Object(self.0.clone())
    }
}

/// One of two objects.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StoredEventBody {
    /// `StoredEventBodyEncrypted`.
    Encrypted(StoredEventBodyEncrypted),
    /// `StoredEventBodyClear`.
    Clear(StoredEventBodyClear),
}

impl Shape for StoredEventBody {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        match (Shape::from_json(json.clone()), Shape::from_json(json)) {
            (Ok(side), Err(_)) => Ok(Self::Encrypted(side)),
            (Err(_), Ok(side)) => Ok(Self::Clear(side)),
            _ => Err(Refusal::here("oneOf")),
        }
    }

    fn to_json(&self) -> Json {
        match self {
            Self::Encrypted(side) => side.to_json(),
            Self::Clear(side) => side.to_json(),
        }
    }
}

impl Contract for StoredEvent {
    const NAME: &'static str = "nucifraga.stored_event";
    const MAJOR: u64 = 1;
}
