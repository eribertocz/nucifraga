//! What is kept: streams of events and blobs (STO-1.2), each with the key of its owner (STO-3).

use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::types::stored_event_1::StoredEventBodyClear;
use nucifraga_contracts::{Code, Hash, Identifier, List, Text, UtcInstant, Whole, form};

/// The number of an event of a stream. The first one is 1, and 0 is the beginning, before it.
pub type EventNumber = Whole<0, 9_007_199_254_740_991>;

/// A path inside the storage, as a report names it.
pub type StoredPath = Text<form::Free, 1, 300>;

/// Which stream.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct StreamName {
    /// What it is about.
    pub kind: StreamKind,
    /// Which one of its kind: `_`, if there is only one.
    pub id: Identifier,
}

/// Whose key closes what is kept. The store finds the key in use, and makes it the first time.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Owner {
    /// It is in clear, so it holds no content.
    Nobody,
    /// The company.
    Company,
    /// A person, or one of their things.
    Person(PersonalKey),
}

/// A key that can be destroyed, and with it what it closes (STO-3.5, STO-3.7).
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct PersonalKey {
    /// The person, by their calculated name.
    pub person: Identifier,
    /// The thing with a key of its own, as a conversation. Without it, the key is that of the person.
    pub thing: Option<Identifier>,
}

/// Whether a write may use the last room of a full disk (STO-1.10).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Room {
    /// It may not.
    Common,
    /// It may: it is an outcome, a stop, the brake, a removal, an expiry or the record of one of them.
    LastActs,
}

/// An event that is still to be written.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NewEvent {
    /// The version of the schema of its body, by the kind of its stream.
    pub schema_version: Whole<1, 9_007_199_254_740_991>,
    /// What it says.
    pub body: StoredEventBodyClear,
}

/// Events that are written together or not at all.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Batch {
    /// Where.
    pub stream: StreamName,
    /// The last event that whoever writes has read.
    pub after: EventNumber,
    /// Whose key closes them.
    pub owner: Owner,
    /// Whether they may use the last room.
    pub room: Room,
    /// The events, in their order.
    pub events: List<NewEvent, 1, 500>,
}

/// What became of a batch.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Appended {
    /// It is on disk, and this is the number of its last event.
    Written(EventNumber),
    /// Nothing was written: the stream does not end where the batch says. Read it, and decide again.
    EndsElsewhere,
}

/// An event that is kept.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Event {
    /// Its place in its stream.
    pub number: EventNumber,
    /// When it was written.
    pub at: UtcInstant,
    /// Who wrote it.
    pub replica: Identifier,
    /// The version of the schema of its body.
    pub schema_version: Whole<1, 9_007_199_254_740_991>,
    /// What it says.
    pub body: Body,
}

/// What an event says, if it can still be read.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Body {
    /// It can.
    Readable(StoredEventBodyClear),
    /// Its key was destroyed, and nobody can read it again.
    Destroyed,
}

/// A content that is written once.
#[derive(Clone, Copy, Debug)]
pub struct Blob<'a> {
    /// Whose key closes it.
    pub owner: &'a Owner,
    /// Whether it may use the last room.
    pub room: Room,
    /// The content.
    pub content: &'a [u8],
}

/// Keeps streams and blobs. What it confirms is still there after a cut of the power.
pub trait Store: Send + Sync {
    /// The events that follow one, in their order: at least one if there are more, and none at the end of the stream.
    ///
    /// # Errors
    ///
    /// The storage cannot be read, or what comes next is damaged.
    fn read(&self, stream: &StreamName, after: EventNumber) -> Result<Vec<Event>, StoreFailure>;

    /// Writes a batch at the end of its stream. Of two that continue the same event, one is written.
    ///
    /// # Errors
    ///
    /// The storage cannot be written, or the batch is too large. Nothing was confirmed.
    fn append(&self, batch: &Batch) -> Result<Appended, StoreFailure>;

    /// Deletes a stream whole. From then on it does not exist for anybody. Deleting it twice is the same as once.
    ///
    /// # Errors
    ///
    /// The storage cannot be written. The deletion may have begun, and is to be asked for again.
    fn delete(&self, stream: &StreamName) -> Result<(), StoreFailure>;

    /// Keeps a blob, and gives the name with which it is read.
    ///
    /// # Errors
    ///
    /// The storage cannot be written.
    fn keep(&self, blob: Blob<'_>) -> Result<Hash, StoreFailure>;

    /// The content of a blob. Nothing, if there is none with this name or its key was destroyed.
    ///
    /// # Errors
    ///
    /// The storage cannot be read, or the blob is damaged.
    fn blob(&self, name: &Hash) -> Result<Option<Vec<u8>>, StoreFailure>;

    /// Destroys a key for ever, and with that of a person those of their things. Destroying it twice is the same as once.
    ///
    /// # Errors
    ///
    /// The storage cannot be written. The key may still be there.
    fn destroy(&self, key: &PersonalKey) -> Result<(), StoreFailure>;
}

/// Why the store could not do what was asked.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StoreFailure {
    /// This is damaged, or should be there and is not.
    Damaged(StoredPath),
    /// The disk cannot be read or written, or is full.
    Unavailable,
    /// An event or a batch is larger than what a stream admits (FMT-3.2): what is long goes in a blob.
    TooLarge,
}

impl StoreFailure {
    /// The code with which it is told.
    pub fn code(&self) -> Code {
        match self {
            Self::Damaged(_) => Code::StoDamaged,
            Self::Unavailable => Code::StoUnavailable,
            Self::TooLarge => Code::LimTooLarge,
        }
    }
}
