//! How a key is stored: closed by another one, or destroyed (FMT-5.1, FMT-5.2, FMT-5.8).

use nucifraga_contracts::{Identifier, UtcInstant};
use nucifraga_ports::{Randomness, StoreFailure};

use crate::cipher::{InstallationKey, Key};
use crate::files::Files;
use crate::layout::{self, KEYS, KEYS_OF_NOBODY, KeyPath, Series, damaged, place_of_key};
use crate::refusal::refused;
use crate::summed::{content, first_line, summed};

/// More than what any of them has.
const BYTES_OF_A_KEY: usize = 1000;

const SECONDS_OF_DAY: u64 = 86_400;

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
    if object.len() > BYTES_OF_A_KEY {
        return None;
    }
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

/// The keys of an owner.
///
/// # Errors
///
/// The disk refuses their folder.
pub(crate) fn of_owner(files: &Files, owner: &Identifier) -> Result<Vec<KeyPath>, StoreFailure> {
    let folder = layout::keys(owner);
    let names = files.names(&folder).map_err(refused(&folder))?;
    let paths = names.iter().filter_map(|name| layout::key(&folder, name));
    Ok(paths.collect())
}

/// Whoever has keys here.
///
/// # Errors
///
/// The disk refuses it.
pub(crate) fn owners(files: &Files) -> Result<Vec<Identifier>, StoreFailure> {
    let names = files.names(KEYS).map_err(refused(KEYS))?;
    let owners = names
        .into_iter()
        .filter_map(|name| Identifier::as_it_came(name).ok());
    Ok(owners.collect())
}

/// The keys of the first level that are damaged, or that this installation key does not open; and those that the disk refuses,
/// as such.
///
/// # Errors
///
/// The disk refuses a folder of them.
pub(crate) fn closed(
    files: &Files,
    key: &InstallationKey,
) -> Result<Vec<StoreFailure>, StoreFailure> {
    let mut closed = Vec::new();
    for owner in owners(files)? {
        for path in of_owner(files, &owner)? {
            match read(files, &path) {
                Ok(Some(StoredKey::Wrapped(wrapped))) if wrapped.by == Wrapper::Installation => {
                    if wrapped.open(&path, &key.0).is_none() {
                        closed.push(damaged(path.as_str()));
                    }
                }
                Ok(_) => {}
                Err(failure) if is_of_first_level(files, &path) => closed.push(failure),
                Err(_) => {}
            }
        }
    }
    Ok(closed)
}

/// Whether the installation key wraps one that is damaged, by its name or by what is left of its file.
fn is_of_first_level(files: &Files, path: &KeyPath) -> bool {
    let (folder, name) = place_of_key(path);
    let is_named = folder == KEYS_OF_NOBODY || Series::Person.number(name).is_some();
    let says_it = || {
        let object = files.read(folder, name, BYTES_OF_A_KEY).ok()??;
        let (_, rest) = first_line(&object)?;
        Some(rest.starts_with(format!("{INSTALLATION_KEY} ").as_bytes()))
    };
    is_named || says_it().unwrap_or_default()
}

fn associated(path: &KeyPath, born: &UtcInstant) -> String {
    ["key", path.as_str(), born.as_str()].join("\0")
}

/// Whether a key that was born then is still to be used. After a year another one follows it, and so it does if it was born
/// more than a day later than now, because the clock was wrong (STO-3.2).
pub(crate) fn is_of_now(born: &UtcInstant, now: &UtcInstant) -> bool {
    let (year, rest) = year_and_rest(born);
    let is_old = (year.saturating_add(1), rest) <= year_and_rest(now);
    !is_old && second_of(born) <= second_of(now).saturating_add(SECONDS_OF_DAY)
}

/// Of `YYYY-MM-DDTHH:MM:SS.mmmZ`.
fn year_and_rest(instant: &UtcInstant) -> (u64, &str) {
    let (year, rest) = instant.as_str().split_once('-').unwrap_or_default();
    (year.parse().unwrap_or_default(), rest)
}

/// How many seconds have passed since 1970, in UTC, which has no other days than those of the calendar.
pub(crate) fn second_of(instant: &UtcInstant) -> u64 {
    let numbers = instant.as_str().split(['-', 'T', ':', '.']);
    let mut numbers = numbers.map(|number| number.parse::<u64>().unwrap_or_default());
    let mut next = || numbers.next().unwrap_or_default();
    let (year, month, day) = (next(), next(), next());
    let years = (1970..year).map(|year| with_leap_day(365, year));
    let months = [
        31,
        with_leap_day(28, year),
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
    ];
    let months = (1..month).zip(months).map(|(_, days)| days);
    let days = years.chain(months).sum::<u64>().saturating_add(day);
    let parts = [
        (days.saturating_sub(1), SECONDS_OF_DAY),
        (next(), 3600),
        (next(), 60),
        (next(), 1),
    ];
    let parts = parts.map(|(count, seconds): (u64, u64)| count.saturating_mul(seconds));
    parts.iter().sum()
}

/// These days, and one more in a leap year.
fn with_leap_day(days: u64, year: u64) -> u64 {
    let is_leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    days.saturating_add(is_leap.into())
}
