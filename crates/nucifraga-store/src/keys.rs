//! How a key is stored: closed by another one, or destroyed (FMT-5.1, FMT-5.2, FMT-5.8).

use nucifraga_contracts::UtcInstant;
use nucifraga_ports::{Randomness, StoreFailure};

use crate::cipher::Key;
use crate::files::Files;
use crate::layout::{KeyPath, damaged, place_of_key};
use crate::refusal::refused;
use crate::summed::{content, first_line, summed};

/// More than what any of them has.
const BYTES_OF_A_KEY: usize = 1000;

/// The first word of one that nobody can use again.
const DESTROYED: &str = "destroyed";
/// How the installation key is named, in what it wraps.
const INSTALLATION_KEY: &str = "storage";

/// A key that is open, with its path.
pub(crate) struct DataKey {
    pub(crate) path: KeyPath,
    pub(crate) key: Key,
}

/// Which key wraps another one.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Wrapper {
    Installation,
    Key(KeyPath),
}

/// What the file of a key holds.
#[derive(Debug, Eq, PartialEq)]
pub(crate) enum StoredKey {
    Wrapped(Wrapped),
    Destroyed,
}

/// A key as it is stored.
#[derive(Debug, Eq, PartialEq)]
pub(crate) struct Wrapped {
    pub(crate) by: Wrapper,
    /// When it was made, which wrapping it again does not change.
    pub(crate) born: UtcInstant,
    closed: Vec<u8>,
}

impl Wrapped {
    /// Wraps a key that goes in this path.
    ///
    /// # Errors
    ///
    /// Those of closing it.
    pub(crate) fn new(
        randomness: &dyn Randomness,
        key: &DataKey,
        (by, with): (Wrapper, &Key),
        born: UtcInstant,
    ) -> Result<Self, StoreFailure> {
        let associated = associated(&key.path, &born);
        let closed = with.close(randomness, key.key.bytes(), associated.as_bytes())?;
        Ok(Self { by, born, closed })
    }

    /// The key. Nothing, if it is not of this path or if another one wraps it.
    pub(crate) fn open(&self, path: &KeyPath, with: &Key) -> Option<DataKey> {
        let bytes = with.open(&self.closed, associated(path, &self.born).as_bytes())?;
        let key = Key::of_bytes(&bytes)?;
        let path = path.clone();
        Some(DataKey { path, key })
    }

    /// What its file holds.
    pub(crate) fn object(&self) -> Vec<u8> {
        let by = match &self.by {
            Wrapper::Installation => INSTALLATION_KEY,
            Wrapper::Key(path) => path.as_str(),
        };
        let line = format!("{by} {}\n", self.born.as_str());
        summed(&[line.as_bytes(), &self.closed].concat())
    }
}

/// What the file of a key holds once it is destroyed.
pub(crate) fn destroyed(now: &UtcInstant) -> Vec<u8> {
    summed(format!("{DESTROYED} {}\n", now.as_str()).as_bytes())
}

/// The key that has this path, if there is one.
///
/// # Errors
///
/// It is damaged, or the disk refuses it.
pub(crate) fn read(files: &Files, path: &KeyPath) -> Result<Option<StoredKey>, StoreFailure> {
    let (folder, name) = place_of_key(path);
    let object = files.read(folder, name, BYTES_OF_A_KEY);
    let object = object.map_err(refused(path.as_str()))?;
    let stored = object.map(|object| stored(&object).ok_or_else(|| damaged(path.as_str())));
    stored.transpose()
}

/// What an object holds. Nothing, if it is not that of a key.
pub(crate) fn stored(object: &[u8]) -> Option<StoredKey> {
    let (line, closed) = first_line(content(object)?)?;
    let (first, instant) = std::str::from_utf8(line).ok()?.split_once(' ')?;
    let born = UtcInstant::as_it_came(instant.to_owned()).ok()?;
    let by = match first {
        DESTROYED => return closed.is_empty().then_some(StoredKey::Destroyed),
        INSTALLATION_KEY => Wrapper::Installation,
        path => Wrapper::Key(KeyPath::as_it_came(path.to_owned()).ok()?),
    };
    let closed = closed.to_vec();
    Some(StoredKey::Wrapped(Wrapped { by, born, closed }))
}

fn associated(path: &KeyPath, born: &UtcInstant) -> String {
    ["key", path.as_str(), born.as_str()].join("\0")
}

/// Whether a key that was born then is still to be used. After a year another one follows it, and so it does if it was born
/// more than a day later than now, because the clock was wrong (STO-3.2).
pub(crate) fn is_of_now(born: &UtcInstant, now: &UtcInstant) -> bool {
    let (year, rest) = year_and_rest(born);
    let is_old = (year.saturating_add(1), rest) <= year_and_rest(now);
    let is_ahead = a_day_later(now).is_some_and(|tomorrow| *born > tomorrow);
    !is_old && !is_ahead
}

/// Of `YYYY-MM-DDTHH:MM:SS.mmmZ`.
fn year_and_rest(instant: &UtcInstant) -> (u32, &str) {
    let (year, rest) = instant.as_str().split_once('-').unwrap_or_default();
    (year.parse().unwrap_or_default(), rest)
}

/// The first of the next days that exists: that of the same month, the first one of the next month or of the next year.
fn a_day_later(now: &UtcInstant) -> Option<UtcInstant> {
    let (day, time) = now.as_str().split_once('T')?;
    let mut parts = day
        .split('-')
        .map(|part| part.parse::<u32>().unwrap_or_default());
    let mut next = || parts.next().unwrap_or_default().saturating_add(1);
    let (year, month, day) = (next(), next(), next());
    let this_year = year.saturating_sub(1);
    let this_month = month.saturating_sub(1);
    let days = [
        (this_year, this_month, day),
        (this_year, month, 1),
        (year, 1, 1),
    ];
    days.iter().find_map(|(year, month, day)| {
        UtcInstant::as_it_came(format!("{year:04}-{month:02}-{day:02}T{time}")).ok()
    })
}
