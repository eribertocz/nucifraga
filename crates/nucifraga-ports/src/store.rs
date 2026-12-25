//! What is kept: streams of events and blobs (STO-1.2), each with the key of its owner (STO-3).

use std::fmt;

use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::types::stored_event_1::StoredEventBodyClear;
use nucifraga_contracts::{Code, Hash, Identifier, List, Refusal, Text, UtcInstant, Whole, form};

/// The number of an event of a stream. The first one is 1.
pub type EventNumber = Whole<1, 9_007_199_254_740_991>;

/// Up to where whoever reads or writes knows a stream.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Known {
    /// Nothing: it is before the first event.
    Nothing,
    /// All, up to this event and with it.
    UpTo(EventNumber),
}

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
    person: Identifier,
    thing: Option<Identifier>,
}

impl PersonalKey {
    /// That of a person, by their calculated name, or that of a thing of theirs that has one of its own, as a
    /// conversation.
    ///
    /// # Errors
    ///
    /// The person is `_`, whose keys are of nobody, or the thing is `person-<n>`, which is a key of the person (FMT-5.8).
    pub fn new(person: Identifier, thing: Option<Identifier>) -> Result<Self, Refusal> {
        let number = thing
            .as_ref()
            .and_then(|thing| thing.as_str().strip_prefix("person-"));
        let is_of_person = |number: &str| number.bytes().all(|one| one.is_ascii_digit());
        if person.as_str() == "_" || number.is_some_and(is_of_person) {
            return Err(Refusal::OutOfSchema {
                at: String::new(),
                keyword: "not",
            });
        }
        Ok(Self { person, thing })
    }

    /// The person.
    pub fn person(&self) -> &Identifier {
        &self.person
    }

    /// The thing. Without it, the key is that of the person.
    pub fn thing(&self) -> Option<&Identifier> {
        self.thing.as_ref()
    }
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
    /// What whoever writes knows of the stream.
    pub after: Known,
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
    /// Nothing was written: the key of its owner was destroyed, and that thing is over (FMT-5.8).
    KeyDestroyed,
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
    pub body: Content<StoredEventBodyClear>,
}

/// What an event or a blob says, if it can still be read.
#[derive(Clone, Eq, PartialEq)]
pub enum Content<T> {
    /// It can.
    Readable(T),
    /// Its key was destroyed, and nobody can read it again. It is not damage.
    Destroyed,
    /// The key that it names, which has this path, is damaged or missing, or is not the one that closed it. If that one is
    /// put back, this can be read again.
    Damaged(StoredPath),
}

/// It may be of a person, so it is not printed (ENG-1.13).
impl<T> fmt::Debug for Content<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Readable(_) => "a content",
            Self::Destroyed => "a destroyed content",
            Self::Damaged(_) => "a content whose key is damaged",
        })
    }
}

/// A content that is written once, and that belongs to one stream (FMT-3.4).
#[derive(Clone, Copy)]
pub struct Blob<'a> {
    /// The stream that will name it, and with which it is deleted.
    pub stream: &'a StreamName,
    /// Whose key closes it.
    pub owner: &'a Owner,
    /// Whether it may use the last room.
    pub room: Room,
    /// The content.
    pub content: &'a [u8],
}

/// Its content may be of a person, so it is not printed (ENG-1.13).
impl fmt::Debug for Blob<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a blob")
    }
}

/// What became of a blob.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Kept {
    /// It is on disk, and in its stream it has this name.
    As(Hash),
    /// Nothing was written: the key of its owner was destroyed, and that thing is over (FMT-5.8).
    KeyDestroyed,
}

/// Keeps streams and blobs. What it confirms is still there after a cut of the power.
pub trait Store: Send + Sync {
    /// The events that follow what is known, in their order: at least one if there are more, and none at the end of the stream.
    /// One whose key is damaged says so, and does not close the others.
    ///
    /// # Errors
    ///
    /// The storage cannot be read, or what comes next is damaged.
    fn read(&self, stream: &StreamName, after: Known) -> Result<Vec<Event>, StoreFailure>;

    /// Writes a batch at the end of its stream. Of two that continue the same event, one is written.
    ///
    /// # Errors
    ///
    /// The storage cannot be written, or the batch is too large. Nothing was confirmed.
    fn append(&self, batch: &Batch) -> Result<Appended, StoreFailure>;

    /// Deletes a stream whole, with its blobs. From then on it does not exist for anybody. Deleting it twice is the same as once.
    ///
    /// # Errors
    ///
    /// The storage cannot be written. The deletion may have begun, and is to be asked for again.
    fn delete(&self, stream: &StreamName) -> Result<(), StoreFailure>;

    /// Keeps a blob, and gives the name with which its stream reads it. The name depends on the owner: it is not to be
    /// calculated from the content.
    ///
    /// # Errors
    ///
    /// The storage cannot be written.
    fn keep(&self, blob: Blob<'_>) -> Result<Kept, StoreFailure>;

    /// The content of a blob of a stream. Nothing, if that stream has none with this name.
    ///
    /// # Errors
    ///
    /// The storage cannot be read, or the blob is damaged.
    fn blob(
        &self,
        stream: &StreamName,
        name: &Hash,
    ) -> Result<Option<Content<Vec<u8>>>, StoreFailure>;

    /// Destroys a key for ever, and with that of a person those of their things. Destroying it twice is the same as once.
    /// A thing whose key was destroyed is never written again, also if it had none yet. A person may come back, with another key.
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
    /// The disk refuses this, and the rest works. It may pass, so it is not damage: whoever asks again tries again.
    Refused(StoredPath),
    /// An event or a batch is larger than what a stream admits (FMT-3.2): what is long goes in a blob.
    TooLarge,
}

impl StoreFailure {
    /// The code with which it is told.
    pub fn code(&self) -> Code {
        match self {
            Self::Damaged(_) => Code::StoDamaged,
            Self::Unavailable | Self::Refused(_) => Code::StoUnavailable,
            Self::TooLarge => Code::LimTooLarge,
        }
    }
}
