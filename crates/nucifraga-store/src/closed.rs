//! Events and blobs, closed with a key (FMT-5.2, FMT-5.3).

use nucifraga_contracts::form::Base64url;
use nucifraga_contracts::types::stored_event_1::{
    StoredEventBody, StoredEventBodyClear, StoredEventBodyEncrypted,
};
use nucifraga_contracts::{Shape, Text, Word};
use nucifraga_ports::{EventNumber, Randomness, StoreFailure, StreamName};

use crate::keys::DataKey;
use crate::layout::KeyPath;

/// The body of an event, as it is stored. Without a key it is in clear.
///
/// # Errors
///
/// It is too large, or those of closing it.
pub(crate) fn close_event(
    randomness: &dyn Randomness,
    key: Option<&DataKey>,
    (stream, number): (&StreamName, EventNumber),
    body: &StoredEventBodyClear,
) -> Result<StoredEventBody, StoreFailure> {
    let Some(DataKey { path, key }) = key else {
        return Ok(StoredEventBody::Clear(body.clone()));
    };
    let plain = body.to_json().canonical();
    let data = key.close(randomness, &plain, of_event(stream, number).as_bytes())?;
    Ok(StoredEventBody::Encrypted(StoredEventBodyEncrypted {
        data: Text::<Base64url, 38, 1_500_000>::of_bytes(&data)
            .map_err(|_| StoreFailure::TooLarge)?,
        key: path.clone(),
    }))
}

/// The body of the event that has this number in this stream. Nothing, if it is not of this place or of this key.
pub(crate) fn open_event(
    key: &DataKey,
    (stream, number): (&StreamName, EventNumber),
    body: &StoredEventBodyEncrypted,
) -> Option<StoredEventBodyClear> {
    let associated = of_event(stream, number);
    let plain = key.key.open(&body.data.bytes(), associated.as_bytes())?;
    StoredEventBodyClear::read(&plain).ok()
}

fn of_event(stream: &StreamName, number: EventNumber) -> String {
    let number = number.get().to_string();
    ["event", stream.kind.word(), stream.id.as_str(), &number].join("\0")
}

/// A blob, as it is stored: the path of its key, which is nothing if it is in clear, a line feed and what it holds.
///
/// # Errors
///
/// Those of closing it.
pub(crate) fn close_blob(
    randomness: &dyn Randomness,
    key: Option<&DataKey>,
    content: &[u8],
) -> Result<Vec<u8>, StoreFailure> {
    let Some(DataKey { path, key }) = key else {
        return Ok([b"\n", content].concat());
    };
    let closed = key.close(randomness, content, of_blob(path).as_bytes())?;
    Ok([path.as_str().as_bytes(), b"\n", &closed].concat())
}

/// The path of the key of a stored blob, if it has one, and what it holds. Nothing, if it does not begin as one.
pub(crate) fn parts_of_blob(stored: &[u8]) -> Option<(Option<KeyPath>, &[u8])> {
    let end = stored.iter().position(|byte| *byte == b'\n')?;
    let (line, content) = stored.split_at_checked(end)?;
    let (_, content) = content.split_first()?;
    if line.is_empty() {
        return Some((None, content));
    }
    let path = String::from_utf8(line.to_vec()).ok()?;
    Some((Some(KeyPath::as_it_came(path).ok()?), content))
}

/// What a blob says. Nothing, if it is not of this key.
pub(crate) fn open_blob(key: &DataKey, closed: &[u8]) -> Option<Vec<u8>> {
    let plain = key.key.open(closed, of_blob(&key.path).as_bytes())?;
    Some(plain.to_vec())
}

fn of_blob(key: &KeyPath) -> String {
    ["blob", key.as_str()].join("\0")
}
