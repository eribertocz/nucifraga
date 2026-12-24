//! How a key is stored: closed by another one, or destroyed (FMT-5.1, FMT-5.2, FMT-5.8).

use nucifraga_contracts::UtcInstant;
use nucifraga_ports::{Randomness, StoreFailure};

use crate::cipher::Key;
use crate::files::Files;
use crate::layout::{KeyPath, damaged, place_of_key};
use crate::refusal::refused;
use crate::summed::{content, summed};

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
    let stored = object.map(|object| {
        let stored = content(&object).and_then(stored);
        stored.ok_or_else(|| damaged(path.as_str()))
    });
    stored.transpose()
}

fn stored(content: &[u8]) -> Option<StoredKey> {
    let end = content.iter().position(|byte| *byte == b'\n')?;
    let (line, closed) = content.split_at_checked(end)?;
    let (first, instant) = std::str::from_utf8(line).ok()?.split_once(' ')?;
    let (_, closed) = closed.split_first()?;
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

/// Whether a key that was born then has to be followed by a new one: they are used for a year (STO-3.2).
pub(crate) fn is_old(born: &UtcInstant, now: &UtcInstant) -> bool {
    let parts = |instant: &UtcInstant| {
        let (year, rest) = instant.as_str().split_once('-')?;
        Some((year.parse::<u32>().ok()?, rest.to_owned()))
    };
    let next = parts(born).map(|(year, rest)| (year.saturating_add(1), rest));
    next <= parts(now)
}
