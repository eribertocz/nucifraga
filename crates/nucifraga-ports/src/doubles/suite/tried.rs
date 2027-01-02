//! A store as the cases speak with it: with names, numbers and texts. Only here they become the types of the port.

use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::types::stored_event_1::StoredEventBodyClear;
use nucifraga_contracts::{Hash, Identifier, Json, List, Object, Refusal, Whole};

use super::Broken;
use crate::{
    Appended, Batch, Blob, Content, EventNumber, Kept, Known, NewEvent, Owner, PersonalKey, Room,
    Store, StoreFailure, StreamName,
};

pub(super) struct Tried<'a>(pub(super) &'a dyn Store);

/// An owner, by the name of the person and that of the thing.
#[derive(Clone, Copy)]
pub(super) enum Who {
    Nobody,
    Company,
    Person(&'static str),
    Thing(&'static str, &'static str),
}

/// What became of a batch, with the number of its last event.
#[derive(Debug, Eq, PartialEq)]
pub(super) enum Answer {
    Written(i64),
    EndsElsewhere,
    KeyDestroyed,
}

/// A text that was read, or that its key took away.
pub(super) type Read = Option<String>;

impl Tried<'_> {
    /// Writes each of these texts after the event with this number, or at the beginning after 0.
    pub(super) fn append(
        &self,
        stream: &str,
        after: i64,
        who: Who,
        said: &[&str],
    ) -> Result<Answer, Broken> {
        let batch = Batch {
            stream: name(stream)?,
            after: known(after)?,
            owner: owner(who)?,
            room: Room::Common,
            events: events(said)?,
        };
        Ok(match self.0.append(&batch)? {
            Appended::Written(written) => Answer::Written(written.last.get()),
            Appended::EndsElsewhere => Answer::EndsElsewhere,
            Appended::KeyDestroyed => Answer::KeyDestroyed,
            Appended::NotTheStart => {
                return Err(Broken::Promise("only a chain of audit has a start"));
            }
        })
    }

    /// The numbers that the store gives at once after an event.
    pub(super) fn numbers(&self, stream: &str, after: i64) -> Result<Vec<i64>, Broken> {
        let events = self.0.read(&name(stream)?, known(after)?)?;
        Ok(events.iter().map(|event| event.number.get()).collect())
    }

    /// What a stream says, from its beginning to its end.
    pub(super) fn said(&self, stream: &str) -> Result<Vec<Read>, Broken> {
        let stream = name(stream)?;
        let mut said = Vec::new();
        let mut after = Known::Nothing;
        loop {
            let events = self.0.read(&stream, after)?;
            let Some(last) = events.last() else {
                return Ok(said);
            };
            // One that does not advance would never end.
            if Known::UpTo(last.number) <= after {
                return Err(Broken::Promise("it gives what follows what is known"));
            }
            after = Known::UpTo(last.number);
            for event in &events {
                said.push(read(&event.body, text)?);
            }
        }
    }

    /// Keeps a blob, and gives its name if its key was not destroyed.
    pub(super) fn keep(
        &self,
        stream: &str,
        who: Who,
        content: &str,
    ) -> Result<Option<Hash>, Broken> {
        let blob = Blob {
            stream: &name(stream)?,
            owner: &owner(who)?,
            room: Room::Common,
            content: content.as_bytes(),
        };
        Ok(match self.0.keep(blob)? {
            Kept::As(name) => Some(name),
            Kept::KeyDestroyed => None,
        })
    }

    /// A blob of a stream, if it has one with this name.
    pub(super) fn blob(&self, stream: &str, blob: Option<&Hash>) -> Result<Option<Read>, Broken> {
        let Some(blob) = blob else {
            return Ok(None);
        };
        let content = self.0.blob(&name(stream)?, blob)?;
        let text = |bytes: &Vec<u8>| String::from_utf8_lossy(bytes).into_owned();
        content.map(|content| read(&content, text)).transpose()
    }

    pub(super) fn delete_blob(&self, stream: &str, blob: Option<&Hash>) -> Result<(), Broken> {
        let stream = name(stream)?;
        let deleted = blob.map(|blob| self.0.delete_blob(&stream, blob));
        Ok(deleted.transpose().map(Option::unwrap_or_default)?)
    }

    pub(super) fn delete(&self, stream: &str) -> Result<(), Broken> {
        Ok(self.0.delete(&name(stream)?)?)
    }

    pub(super) fn destroy(&self, person: &str, thing: Option<&str>) -> Result<(), Broken> {
        Ok(self.0.destroy(&key(person, thing)?)?)
    }
}

pub(super) fn name(id: &str) -> Result<StreamName, Refusal> {
    Identifier::ours(id).map(|id| StreamName {
        kind: StreamKind::Conversation,
        id,
    })
}

pub(super) fn known(number: i64) -> Result<Known, Refusal> {
    match number {
        0 => Ok(Known::Nothing),
        number => EventNumber::new(number).map(Known::UpTo),
    }
}

fn owner(who: Who) -> Result<Owner, Refusal> {
    match who {
        Who::Nobody => Ok(Owner::Nobody),
        Who::Company => Ok(Owner::Company),
        Who::Person(person) => key(person, None).map(Owner::Person),
        Who::Thing(person, thing) => key(person, Some(thing)).map(Owner::Person),
    }
}

fn key(person: &str, thing: Option<&str>) -> Result<PersonalKey, Refusal> {
    let thing = thing.map(Identifier::ours).transpose()?;
    PersonalKey::new(Identifier::ours(person)?, thing)
}

const SAID: &str = "said";

/// Each one is `{"said": "<text>"}`.
pub(super) fn events(said: &[&str]) -> Result<List<NewEvent, 1, 500>, Refusal> {
    let schema_version = Whole::new(1)?;
    let event = |text: &&str| {
        let member = (SAID.to_owned(), Json::Text((*text).to_owned()));
        let body = StoredEventBodyClear::new(Object::new(vec![member]).unwrap_or_default());
        body.map(|body| NewEvent {
            schema_version,
            body,
        })
    };
    let events: Result<Vec<NewEvent>, Refusal> = said.iter().map(event).collect();
    List::new(events?)
}

fn text(body: &StoredEventBodyClear) -> String {
    match body.object().get(SAID) {
        Some(Json::Text(text)) => text.clone(),
        _ => String::new(),
    }
}

/// No case damages a key.
fn read<T>(content: &Content<T>, text: impl Fn(&T) -> String) -> Result<Read, Broken> {
    match content {
        Content::Readable(content) => Ok(Some(text(content))),
        Content::Destroyed => Ok(None),
        Content::Damaged(path) => Err(StoreFailure::Damaged(path.clone()).into()),
    }
}
