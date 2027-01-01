//! Written by `cargo xtask types` from `contracts/schemas/`. Not edited by hand (CON-1.3).

use crate::{
    Contract, Json, List, Object, Refusal, Shape, Text, Whole, Word, fields::Fields,
    fields::Members, form,
};

/// A file of the outside copy. FMT-4.5.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutsideSeal {
    /// The stored events of `authority` since the file before.
    pub authority: List<OutsideSealAuthority, 0, 100000>,
    /// `contract_version`.
    pub contract_version: Text<form::Release<1>, 0, 40>,
    /// Those that left the list since the file before.
    pub left: List<OutsideSealLeft, 0, 1000000>,
    /// `lines`.
    pub lines: List<OutsideSealLine, 0, 1000000>,
    /// whole: `lines` is the whole list of heads. changes: only what changed since the file of the seal before. none: the storage no longer has that list, and `lines` and `left` are empty.
    pub list: OutsideSealList,
    /// Those of `removals`.
    pub removals: List<OutsideSealRemoval, 0, 100000>,
    /// The stored event of the seal (`nucifraga.stored_event`), as it is in the storage. Its body is `nucifraga.seal`, and whoever reads it checks it with that schema.
    pub seal: OutsideSealSeal,
}

impl Shape for OutsideSeal {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let authority = fields.required("authority")?;
        fields.constant("contract", "nucifraga.outside_seal")?;
        let contract_version = fields.required("contract_version")?;
        let left = fields.required("left")?;
        let lines = fields.required("lines")?;
        let list = fields.required("list")?;
        let removals = fields.required("removals")?;
        let seal = fields.required("seal")?;
        fields.end()?;
        Ok(Self {
            authority,
            contract_version,
            left,
            lines,
            list,
            removals,
            seal,
        })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.add("authority", Some(&self.authority));
        members.constant("contract", "nucifraga.outside_seal");
        members.add("contract_version", Some(&self.contract_version));
        members.add("left", Some(&self.left));
        members.add("lines", Some(&self.lines));
        members.add("list", Some(&self.list));
        members.add("removals", Some(&self.removals));
        members.add("seal", Some(&self.seal));
        members.json()
    }
}

/// An object of the contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutsideSealAuthority {
    /// `at`.
    pub at: Text<form::Moment, 0, 200>,
    /// `body`.
    pub body: OutsideSealAuthorityBody,
    /// `contract_version`.
    pub contract_version: Text<form::Release<1>, 0, 40>,
    /// `n`.
    pub n: Whole<1, 9007199254740991>,
    /// `previous`.
    pub previous: Text<form::Digest, 0, 200>,
    /// `replica`.
    pub replica: Text<form::Identifier, 0, 200>,
    /// `schema_version`.
    pub schema_version: Whole<1, 9007199254740991>,
}

impl Shape for OutsideSealAuthority {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let at = fields.required("at")?;
        let body = fields.required("body")?;
        fields.constant("contract", "nucifraga.stored_event")?;
        let contract_version = fields.required("contract_version")?;
        fields.constant("kind", "authority")?;
        let n = fields.required("n")?;
        let previous = fields.required("previous")?;
        let replica = fields.required("replica")?;
        let schema_version = fields.required("schema_version")?;
        fields.end()?;
        Ok(Self {
            at,
            body,
            contract_version,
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
        members.constant("kind", "authority");
        members.add("n", Some(&self.n));
        members.add("previous", Some(&self.previous));
        members.add("replica", Some(&self.replica));
        members.add("schema_version", Some(&self.schema_version));
        members.json()
    }
}

/// Any object that does not have `key` and `data` together.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutsideSealAuthorityBody(Object);

impl OutsideSealAuthorityBody {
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

impl Shape for OutsideSealAuthorityBody {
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

/// An object of the contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutsideSealLeft {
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
    /// `why`.
    pub why: OutsideSealLeftWhy,
}

impl Shape for OutsideSealLeft {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let first = fields.required("first")?;
        let hash = fields.required("hash")?;
        let id = fields.required("id")?;
        let kind = fields.required("kind")?;
        let n = fields.required("n")?;
        let why = fields.required("why")?;
        fields.end()?;
        Ok(Self {
            first,
            hash,
            id,
            kind,
            n,
            why,
        })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.add("first", Some(&self.first));
        members.add("hash", Some(&self.hash));
        members.add("id", Some(&self.id));
        members.add("kind", Some(&self.kind));
        members.add("n", Some(&self.n));
        members.add("why", Some(&self.why));
        members.json()
    }
}

/// One of these words.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum OutsideSealLeftWhy {
    /// `expired`.
    Expired,
    /// `forgotten`.
    Forgotten,
    /// `taken`.
    Taken,
}

impl Word for OutsideSealLeftWhy {
    const ALL: &'static [Self] = &[Self::Expired, Self::Forgotten, Self::Taken];

    fn word(self) -> &'static str {
        match self {
            Self::Expired => "expired",
            Self::Forgotten => "forgotten",
            Self::Taken => "taken",
        }
    }
}

/// An object of the contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutsideSealLine {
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

impl Shape for OutsideSealLine {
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

/// One of these words.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum OutsideSealList {
    /// `whole`.
    Whole,
    /// `changes`.
    Changes,
    /// `none`.
    None,
}

impl Word for OutsideSealList {
    const ALL: &'static [Self] = &[Self::Whole, Self::Changes, Self::None];

    fn word(self) -> &'static str {
        match self {
            Self::Whole => "whole",
            Self::Changes => "changes",
            Self::None => "none",
        }
    }
}

/// An object of the contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutsideSealRemoval {
    /// `at`.
    pub at: Text<form::Moment, 0, 200>,
    /// `body`.
    pub body: OutsideSealRemovalBody,
    /// `contract_version`.
    pub contract_version: Text<form::Release<1>, 0, 40>,
    /// `n`.
    pub n: Whole<1, 9007199254740991>,
    /// `previous`.
    pub previous: Text<form::Digest, 0, 200>,
    /// `replica`.
    pub replica: Text<form::Identifier, 0, 200>,
    /// `schema_version`.
    pub schema_version: Whole<1, 9007199254740991>,
}

impl Shape for OutsideSealRemoval {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let at = fields.required("at")?;
        let body = fields.required("body")?;
        fields.constant("contract", "nucifraga.stored_event")?;
        let contract_version = fields.required("contract_version")?;
        fields.constant("kind", "removals")?;
        let n = fields.required("n")?;
        let previous = fields.required("previous")?;
        let replica = fields.required("replica")?;
        let schema_version = fields.required("schema_version")?;
        fields.end()?;
        Ok(Self {
            at,
            body,
            contract_version,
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
        members.constant("kind", "removals");
        members.add("n", Some(&self.n));
        members.add("previous", Some(&self.previous));
        members.add("replica", Some(&self.replica));
        members.add("schema_version", Some(&self.schema_version));
        members.json()
    }
}

/// Any object that does not have `key` and `data` together.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutsideSealRemovalBody(Object);

impl OutsideSealRemovalBody {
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

impl Shape for OutsideSealRemovalBody {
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

/// An object of the contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutsideSealSeal {
    /// `at`.
    pub at: Text<form::Moment, 0, 200>,
    /// `body`.
    pub body: OutsideSealSealBody,
    /// `contract_version`.
    pub contract_version: Text<form::Release<1>, 0, 40>,
    /// `n`.
    pub n: Whole<1, 9007199254740991>,
    /// `previous`.
    pub previous: Text<form::Digest, 0, 200>,
    /// `replica`.
    pub replica: Text<form::Identifier, 0, 200>,
    /// `schema_version`.
    pub schema_version: Whole<1, 9007199254740991>,
}

impl Shape for OutsideSealSeal {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let at = fields.required("at")?;
        let body = fields.required("body")?;
        fields.constant("contract", "nucifraga.stored_event")?;
        let contract_version = fields.required("contract_version")?;
        fields.constant("kind", "seals")?;
        let n = fields.required("n")?;
        let previous = fields.required("previous")?;
        let replica = fields.required("replica")?;
        let schema_version = fields.required("schema_version")?;
        fields.end()?;
        Ok(Self {
            at,
            body,
            contract_version,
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
        members.constant("kind", "seals");
        members.add("n", Some(&self.n));
        members.add("previous", Some(&self.previous));
        members.add("replica", Some(&self.replica));
        members.add("schema_version", Some(&self.schema_version));
        members.json()
    }
}

/// Any object that does not have `key` and `data` together.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OutsideSealSealBody(Object);

impl OutsideSealSealBody {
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

impl Shape for OutsideSealSealBody {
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

impl Contract for OutsideSeal {
    const NAME: &'static str = "nucifraga.outside_seal";
    const MAJOR: u64 = 1;
}
