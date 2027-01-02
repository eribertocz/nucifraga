//! What the record holds, read once from its documents: events, seals and lines of the list of heads.

use serde_json::{Value, json};

use crate::hash::{self, Hash};
use crate::schema::{Schemas, admits};

/// A stored event whose form is right (FMT-3.3).
pub(crate) struct Event {
    pub(crate) n: u64,
    pub(crate) kind: String,
    pub(crate) at: String,
    pub(crate) replica: String,
    pub(crate) previous: Hash,
    pub(crate) body: Value,
    pub(crate) hash: Hash,
}

impl Event {
    /// Nothing, if it does not have the form of its schema. Its body has its own.
    pub(crate) fn read(document: &Value, schemas: &Schemas) -> Option<Self> {
        if !admits(&schemas.stored_event, document) {
            return None;
        }
        Some(Self {
            n: number(document, "n")?,
            kind: text(document, "kind")?,
            at: text(document, "at")?,
            replica: text(document, "replica")?,
            previous: hash_in(document, "previous")?,
            body: document.get("body")?.clone(),
            hash: Hash::of_document(document)?,
        })
    }
}

/// The end of a stream, as a seal or its list of heads says it (FMT-4.3).
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Line {
    pub(crate) kind: String,
    pub(crate) id: String,
    pub(crate) first: u64,
    pub(crate) n: u64,
    pub(crate) hash: Hash,
}

impl Line {
    pub(crate) fn read(line: &Value) -> Option<Self> {
        Self::of_stream(text(line, "kind")?, text(line, "id")?, line)
    }

    fn of_stream(kind: String, id: String, line: &Value) -> Option<Self> {
        Some(Self {
            kind,
            id,
            first: number(line, "first")?,
            n: number(line, "n")?,
            hash: hash_in(line, "hash")?,
        })
    }

    /// As it is in a part of the list.
    pub(crate) fn document(&self) -> Value {
        json!({
            "kind": self.kind,
            "id": self.id,
            "first": self.first,
            "n": self.n,
            "hash": self.hash.to_string(),
        })
    }
}

/// What a restore was, as the seal after it says it (FMT-4.8).
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Order {
    /// Somebody restored a backup, or undid it.
    Restored,
    /// The outside place answered again.
    Joined,
    /// Nobody restored: what there was had been cut.
    Nobody,
}

pub(crate) struct Restore {
    pub(crate) order: Order,
    /// Whether it saw the outside place, and nothing was left to join.
    pub(crate) saw_everything: bool,
    pub(crate) outside: Option<End>,
}

/// The seal outside that a restore names.
pub(crate) struct End {
    pub(crate) number: u64,
    pub(crate) hash: Hash,
    pub(crate) at: String,
}

/// Each `kid` with its signature.
pub(crate) type Signatures = Vec<(String, String)>;

/// A seal whose form is right (FMT-4.3). Two are the same if they have the same hash, which leaves out who signed them.
pub(crate) struct Seal {
    pub(crate) hash: Hash,
    pub(crate) installation: String,
    pub(crate) number: u64,
    pub(crate) at: String,
    pub(crate) before: Option<Hash>,
    /// The ends of the chains of the living replicas.
    pub(crate) living: Vec<Line>,
    pub(crate) heads: Hash,
    /// The name of the blob of its index of heads.
    pub(crate) heads_blob: Hash,
    /// The `kid` that it says, and the public part of its key.
    pub(crate) kid: String,
    key: String,
    /// The `kid` of the key that signed the seal before, if this one changes it.
    pub(crate) kid_before: Option<String>,
    /// Whether it names the end of `authority`, and that of some month of `removals`.
    pub(crate) has_authority: bool,
    pub(crate) has_removals: bool,
    pub(crate) restore: Option<Restore>,
    pub(crate) signatures: Signatures,
}

impl Seal {
    /// Nothing, if it does not have the form of its schema.
    pub(crate) fn read(document: &Value, schemas: &Schemas) -> Option<Self> {
        if !admits(&schemas.seal, document) {
            return None;
        }
        let key = document.get("key")?;
        let living = document.get("chains")?.as_array()?.iter();
        let signatures = document.get("signatures")?.as_array()?.iter();
        Some(Self {
            hash: Hash::of_document(document)?,
            installation: text(document, "installation")?,
            number: number(document, "number")?,
            at: text(document, "at")?,
            before: hash_in(document, "seal_before"),
            living: living
                .map(|chain| Line::of_stream("audit".to_owned(), text(chain, "replica")?, chain))
                .collect::<Option<_>>()?,
            heads: hash_in(document, "heads")?,
            heads_blob: hash_in(document, "heads_blob")?,
            kid: text(key, "kid")?,
            key: text(key, "x")?,
            kid_before: document
                .get("key_before")
                .and_then(|before| text(before, "kid")),
            has_authority: document.get("authority")?.is_object(),
            has_removals: !document.get("removals")?.as_array()?.is_empty(),
            restore: document.get("restore").and_then(Restore::read),
            signatures: signatures
                .map(|one| Some((text(one, "kid")?, text(one, "value")?)))
                .collect::<Option<_>>()?,
        })
    }

    /// Whether this key signed it. Of several signatures with its `kid`, the first one counts.
    pub(crate) fn is_signed_by(&self, key: &str) -> bool {
        let kid = hash::kid(key);
        let signature = self.signatures.iter().find(|(one, _)| *one == kid);
        signature.is_some_and(|(_, signature)| self.hash.is_signed(key, signature))
    }

    /// Whether its key is the one that it says, and signed it.
    pub(crate) fn is_signed(&self) -> bool {
        hash::kid(&self.key) == self.kid && self.is_signed_by(&self.key)
    }

    /// Whether it changes the key of this other seal, which it names, and both keys signed it.
    pub(crate) fn changes_key_of(&self, other: &Self) -> bool {
        self.kid_before.as_ref() == Some(&other.kid)
            && self.is_signed_by(&self.key)
            && self.is_signed_by(&other.key)
    }

    /// Whether it brings a signature of the key that it changes, right or not.
    pub(crate) fn has_signature_of_before(&self) -> bool {
        let before = self.kid_before.as_ref();
        before.is_some_and(|before| self.signatures.iter().any(|(kid, _)| kid == before))
    }

    /// The seals that it names, and so answers for.
    pub(crate) fn names(&self) -> impl Iterator<Item = Hash> {
        let outside = self.outside().map(|end| end.hash);
        self.before.into_iter().chain(outside)
    }

    /// The end outside that its restore joins.
    pub(crate) fn outside(&self) -> Option<&End> {
        self.restore.as_ref()?.outside.as_ref()
    }

    /// Whether it is the first one after a restore, or after a cut: what it joins does not count.
    pub(crate) fn begins_again(&self) -> bool {
        let restore = self.restore.as_ref();
        restore.is_some_and(|restore| restore.order != Order::Joined)
    }

    pub(crate) fn has_order(&self, order: Order) -> bool {
        let restore = self.restore.as_ref();
        restore.is_some_and(|restore| restore.order == order)
    }
}

impl Restore {
    fn read(document: &Value) -> Option<Self> {
        let outside = document.get("outside")?;
        Some(Self {
            order: match text(document, "order")?.as_str() {
                "joined" => Order::Joined,
                "none" => Order::Nobody,
                _ => Order::Restored,
            },
            saw_everything: text(document, "place")? == "read",
            outside: End::read(outside),
        })
    }
}

impl End {
    fn read(document: &Value) -> Option<Self> {
        Some(Self {
            number: number(document, "number")?,
            hash: hash_in(document, "hash")?,
            at: text(document, "at")?,
        })
    }
}

/// A member that is a text. The schema said already which ones are there.
pub(crate) fn text(document: &Value, name: &str) -> Option<String> {
    document.get(name)?.as_str().map(str::to_owned)
}

pub(crate) fn number(document: &Value, name: &str) -> Option<u64> {
    document.get(name)?.as_u64()
}

pub(crate) fn hash_in(document: &Value, name: &str) -> Option<Hash> {
    Hash::of_digits(document.get(name)?.as_str()?)
}
