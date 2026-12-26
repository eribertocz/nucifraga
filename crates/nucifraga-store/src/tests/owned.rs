//! What the tests of keys share: streams, events and blobs of an owner, as the port speaks of them.

use std::path::Path;

use nucifraga_contracts::types::shared::StreamKind;
use nucifraga_contracts::{Hash, Identifier, Json};
use nucifraga_ports::doubles::FixedClock;
use nucifraga_ports::{
    Appended, Batch, Blob, Content, EventNumber, Kept, Known, Owner, PersonalKey, Room, Store,
    StoreFailure, StreamName,
};

use super::invented::{Chance, KEY, RESERVE, and_tidied, events, instant, key, known};
use crate::{Directory, Disk, OpenFailure, Opened, Outside, Settings};

/// Texts that nobody writes in clear.
pub(super) const SAID: &str = "why did the north fall";
pub(super) const BLOB: &[u8] = b"the north fell for lack of stock";

pub(super) fn ana(thing: Option<&str>) -> PersonalKey {
    let thing = thing.map(|thing| Identifier::ours(thing).unwrap());
    PersonalKey::new(Identifier::ours("ana").unwrap(), thing).unwrap()
}

/// A conversation of hers, with a key of its own.
pub(super) fn talk() -> Owner {
    Owner::Person(ana(Some("c1")))
}

pub(super) fn conversation(id: &str) -> StreamName {
    StreamName {
        kind: StreamKind::Conversation,
        id: Identifier::ours(id).unwrap(),
    }
}

/// Opens it with an installation key, at an instant, and ends what was left half done in its streams.
pub(super) fn open_as(
    path: &Path,
    disk: impl Disk + 'static,
    byte: u8,
    now: &str,
) -> Result<Opened, OpenFailure> {
    let settings = Settings {
        path: path.to_owned(),
        replica: Identifier::ours("r1").unwrap(),
        key: key(byte),
        reserve: RESERVE,
    };
    let outside = Outside {
        disk: Box::new(disk),
        clock: Box::new(FixedClock::at(instant(now))),
        randomness: Box::new(Chance),
    };
    and_tidied(Directory::open(settings, outside)?)
}

pub(super) const TODAY: &str = "2026-12-23T10:00:00.000Z";

pub(super) fn open_on(path: &Path, disk: impl Disk + 'static) -> Directory {
    open_as(path, disk, KEY, TODAY).unwrap().directory
}

pub(super) fn append(
    store: &Directory,
    id: &str,
    after: i64,
    owner: &Owner,
    text: &str,
) -> Result<Appended, StoreFailure> {
    Store::append(
        store,
        &Batch {
            stream: conversation(id),
            after: known(after),
            owner: owner.clone(),
            room: Room::Common,
            events: events(&[text]),
        },
    )
}

pub(super) fn written(store: &Directory, id: &str, after: i64, owner: &Owner, text: &str) {
    let number = EventNumber::new(after.checked_add(1).unwrap()).unwrap();
    let answer = append(store, id, after, owner, text);
    assert_eq!(answer, Ok(Appended::Written(number)));
}

/// The texts of a stream. One whose key was destroyed is nothing.
///
/// # Errors
///
/// Also if the key of one is damaged.
pub(super) fn said(store: &Directory, id: &str) -> Result<Vec<Option<String>>, StoreFailure> {
    let said = contents(store, id)?
        .into_iter()
        .map(|content| match content {
            Content::Readable(text) => Ok(Some(text)),
            Content::Destroyed => Ok(None),
            Content::Damaged(path) => Err(StoreFailure::Damaged(path)),
        });
    said.collect()
}

/// What each event of a stream says.
pub(super) fn contents(store: &Directory, id: &str) -> Result<Vec<Content<String>>, StoreFailure> {
    let mut contents = Vec::new();
    let mut after = Known::Nothing;
    loop {
        let events = Store::read(store, &conversation(id), after)?;
        let Some(last) = events.last() else {
            return Ok(contents);
        };
        after = Known::UpTo(last.number);
        contents.extend(events.into_iter().map(|event| match event.body {
            Content::Destroyed => Content::Destroyed,
            Content::Damaged(path) => Content::Damaged(path),
            Content::Readable(body) => match body.object().get("said") {
                Some(Json::Text(text)) => Content::Readable(text.clone()),
                _ => panic!("it says nothing"),
            },
        }));
    }
}

pub(super) fn keep(store: &Directory, id: &str, owner: &Owner) -> Result<Kept, StoreFailure> {
    let stream = &conversation(id);
    let room = Room::Common;
    let content = BLOB;
    Store::keep(
        store,
        Blob {
            stream,
            owner,
            room,
            content,
        },
    )
}

pub(super) fn kept(store: &Directory, id: &str, owner: &Owner) -> Hash {
    match keep(store, id, owner) {
        Ok(Kept::As(name)) => name,
        other => panic!("{other:?}"),
    }
}

pub(super) fn blob(
    store: &Directory,
    id: &str,
    name: &Hash,
) -> Result<Option<Content<Vec<u8>>>, StoreFailure> {
    Store::blob(store, &conversation(id), name)
}
