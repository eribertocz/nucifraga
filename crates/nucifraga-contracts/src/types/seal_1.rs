//! Written by `cargo xtask types` from `contracts/schemas/`. Not edited by hand (CON-1.3).

use crate::{
    Contract, Json, List, Refusal, Shape, Text, Whole, Word, fields::Fields, fields::Members, form,
};

/// A seal. FMT-4.3. It is the body of an event of `seals`. Its hash is without `signatures` (FMT-2.6).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Seal {
    /// `at`.
    pub at: Text<form::Moment, 0, 200>,
    /// The end of `authority`. null: it does not exist yet.
    pub authority: Option<SealAuthority>,
    /// The end of the audit chain of each living replica.
    pub chains: List<SealChain, 1, 1000>,
    /// FMT-3.7.
    pub clock: SealClock,
    /// `contract_version`.
    pub contract_version: Text<form::Release<1>, 0, 40>,
    /// The hash of `nucifraga.heads_index`.
    pub heads: Text<form::Digest, 0, 200>,
    /// The name of its blob, in `seals`.
    pub heads_blob: Text<form::Digest, 0, 200>,
    /// `installation`.
    pub installation: Text<form::Uuid, 0, 200>,
    /// The key that signs it.
    pub key: SealKey,
    /// The key that signed the seal before, and the number of the seal in which it began. Only in the seal in which another one begins (FMT-4.5).
    pub key_before: Option<SealKeyBefore>,
    /// The number of the seal in which that key began: this same one, if it is that.
    pub key_since: Whole<1, 9007199254740991>,
    /// One more than the greater of the seal before it and the one outside that its `restore` names. It is not the number of its event.
    pub number: Whole<1, 9007199254740991>,
    /// Whether a passkey ever existed in this installation.
    pub passkeys: SealPasskeys,
    /// `removals`.
    pub removals: List<SealRemoval, 0, 1000>,
    /// `nucifraga.restore`, only in the first seal after a restore or a cut.
    pub restore: Option<crate::types::restore_1::Restore>,
    /// That of the event before it in `seals`. null: it is the first one.
    pub seal_before: Option<Text<form::Digest, 0, 200>>,
    /// FMT-2.6. Two only in a change of key signed by both.
    pub signatures: List<SealSignature, 1, 2>,
}

impl Shape for Seal {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let at = fields.required("at")?;
        let authority = fields.required("authority")?;
        let chains = fields.required("chains")?;
        let clock = fields.required("clock")?;
        fields.constant("contract", "nucifraga.seal")?;
        let contract_version = fields.required("contract_version")?;
        let heads = fields.required("heads")?;
        let heads_blob = fields.required("heads_blob")?;
        let installation = fields.required("installation")?;
        let key = fields.required("key")?;
        let key_before = fields.required("key_before")?;
        let key_since = fields.required("key_since")?;
        let number = fields.required("number")?;
        let passkeys = fields.required("passkeys")?;
        let removals = fields.required("removals")?;
        let restore = fields.required("restore")?;
        let seal_before = fields.required("seal_before")?;
        let signatures = fields.required("signatures")?;
        fields.end()?;
        Ok(Self {
            at,
            authority,
            chains,
            clock,
            contract_version,
            heads,
            heads_blob,
            installation,
            key,
            key_before,
            key_since,
            number,
            passkeys,
            removals,
            restore,
            seal_before,
            signatures,
        })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.add("at", Some(&self.at));
        members.add("authority", Some(&self.authority));
        members.add("chains", Some(&self.chains));
        members.add("clock", Some(&self.clock));
        members.constant("contract", "nucifraga.seal");
        members.add("contract_version", Some(&self.contract_version));
        members.add("heads", Some(&self.heads));
        members.add("heads_blob", Some(&self.heads_blob));
        members.add("installation", Some(&self.installation));
        members.add("key", Some(&self.key));
        members.add("key_before", Some(&self.key_before));
        members.add("key_since", Some(&self.key_since));
        members.add("number", Some(&self.number));
        members.add("passkeys", Some(&self.passkeys));
        members.add("removals", Some(&self.removals));
        members.add("restore", Some(&self.restore));
        members.add("seal_before", Some(&self.seal_before));
        members.add("signatures", Some(&self.signatures));
        members.json()
    }
}

/// An object of the contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SealAuthority {
    /// `first`.
    pub first: Whole<1, 9007199254740991>,
    /// `hash`.
    pub hash: Text<form::Digest, 0, 200>,
    /// `n`.
    pub n: Whole<1, 9007199254740991>,
}

impl Shape for SealAuthority {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let first = fields.required("first")?;
        let hash = fields.required("hash")?;
        let n = fields.required("n")?;
        fields.end()?;
        Ok(Self { first, hash, n })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.add("first", Some(&self.first));
        members.add("hash", Some(&self.hash));
        members.add("n", Some(&self.n));
        members.json()
    }
}

/// An object of the contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SealChain {
    /// The first event that there is: 1, unless its beginning expired (FMT-4.4).
    pub first: Whole<1, 9007199254740991>,
    /// `hash`.
    pub hash: Text<form::Digest, 0, 200>,
    /// `n`.
    pub n: Whole<1, 9007199254740991>,
    /// `replica`.
    pub replica: Text<form::Identifier, 0, 200>,
}

impl Shape for SealChain {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let first = fields.required("first")?;
        let hash = fields.required("hash")?;
        let n = fields.required("n")?;
        let replica = fields.required("replica")?;
        fields.end()?;
        Ok(Self {
            first,
            hash,
            n,
            replica,
        })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.add("first", Some(&self.first));
        members.add("hash", Some(&self.hash));
        members.add("n", Some(&self.n));
        members.add("replica", Some(&self.replica));
        members.json()
    }
}

/// One of these words.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum SealClock {
    /// `agreed`.
    Agreed,
    /// `doubted`.
    Doubted,
}

impl Word for SealClock {
    const ALL: &'static [Self] = &[Self::Agreed, Self::Doubted];

    fn word(self) -> &'static str {
        match self {
            Self::Agreed => "agreed",
            Self::Doubted => "doubted",
        }
    }
}

/// An object of the contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SealKey {
    /// `kid`.
    pub kid: Text<form::Bytes<32>, 0, 43>,
    /// The public part, as in its JWK.
    pub x: Text<form::Bytes<32>, 0, 43>,
}

impl Shape for SealKey {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let kid = fields.required("kid")?;
        let x = fields.required("x")?;
        fields.end()?;
        Ok(Self { kid, x })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.add("kid", Some(&self.kid));
        members.add("x", Some(&self.x));
        members.json()
    }
}

/// An object of the contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SealKeyBefore {
    /// `kid`.
    pub kid: Text<form::Bytes<32>, 0, 43>,
    /// `since`.
    pub since: Whole<1, 9007199254740991>,
}

impl Shape for SealKeyBefore {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let kid = fields.required("kid")?;
        let since = fields.required("since")?;
        fields.end()?;
        Ok(Self { kid, since })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.add("kid", Some(&self.kid));
        members.add("since", Some(&self.since));
        members.json()
    }
}

/// One of these words.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum SealPasskeys {
    /// `never`.
    Never,
    /// `once`.
    Once,
}

impl Word for SealPasskeys {
    const ALL: &'static [Self] = &[Self::Never, Self::Once];

    fn word(self) -> &'static str {
        match self {
            Self::Never => "never",
            Self::Once => "once",
        }
    }
}

/// An object of the contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SealRemoval {
    /// `first`.
    pub first: Whole<1, 9007199254740991>,
    /// `hash`.
    pub hash: Text<form::Digest, 0, 200>,
    /// `month`.
    pub month: Text<form::Month, 0, 6>,
    /// `n`.
    pub n: Whole<1, 9007199254740991>,
}

impl Shape for SealRemoval {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        let first = fields.required("first")?;
        let hash = fields.required("hash")?;
        let month = fields.required("month")?;
        let n = fields.required("n")?;
        fields.end()?;
        Ok(Self {
            first,
            hash,
            month,
            n,
        })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.add("first", Some(&self.first));
        members.add("hash", Some(&self.hash));
        members.add("month", Some(&self.month));
        members.add("n", Some(&self.n));
        members.json()
    }
}

/// An object of the contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SealSignature {
    /// `kid`.
    pub kid: Text<form::Bytes<32>, 0, 43>,
    /// `value`.
    pub value: Text<form::Bytes<64>, 0, 86>,
}

impl Shape for SealSignature {
    fn from_json(json: Json) -> Result<Self, Refusal> {
        let mut fields = Fields::of(json)?;
        fields.constant("alg", "Ed25519")?;
        let kid = fields.required("kid")?;
        let value = fields.required("value")?;
        fields.end()?;
        Ok(Self { kid, value })
    }

    fn to_json(&self) -> Json {
        let mut members = Members::default();
        members.constant("alg", "Ed25519");
        members.add("kid", Some(&self.kid));
        members.add("value", Some(&self.value));
        members.json()
    }
}

impl Contract for Seal {
    const NAME: &'static str = "nucifraga.seal";
    const MAJOR: u64 = 1;
}
