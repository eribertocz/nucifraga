//! The record as a whole, by FMT-4.11.

use std::path::Path;

use crate::arguments::Order;
use crate::disk::{Found, Refused};
use crate::fault::{Fault, Note, Said, date};
use crate::installation::{self, Stop};
use crate::outside::{self, Looked, Outside};
use crate::record::{Order as RestoreOrder, Seal};
use crate::schema::Schemas;
use crate::seals::{Change, Seals};
use crate::storage::{Records, SealStream, Sealed, check_chains};

/// What was found, and what is told.
pub(crate) struct Outcome {
    pub(crate) faults: Vec<Fault>,
    pub(crate) notes: Vec<Note>,
}

/// What is looked at, and with what.
struct Look<'a> {
    keys: &'a [String],
    schemas: &'a Schemas,
}

/// Looks at the folders, the outside one before the storage: what the service writes meanwhile in both is then never
/// taken for a cut.
///
/// It fails if `installation` or `format` are damaged, or if a newer version wrote the storage.
pub(crate) fn verify(order: &Order, schemas: &Schemas) -> Result<Outcome, Stop> {
    let look = Look {
        keys: &order.keys,
        schemas,
    };
    let outside = order
        .outside
        .as_ref()
        .map(|folder| Outside::read(folder, schemas));
    let Some(storage) = &order.storage else {
        return outside
            .transpose()
            .map(|outside| look.at_outside(&outside.unwrap_or_default()));
    };
    installation::check_format(storage)?;
    let Found::Whole(installation) = installation::read(storage)? else {
        return Err(Stop::Damaged("installation"));
    };
    let outside = outside.transpose()?;
    if let Some(outside) = &outside {
        outside.check_installation(&installation)?;
    }
    let look = || look.at_storage(storage, &installation, outside.as_ref());
    match look() {
        Ok(first) if first.faults.is_empty() => Ok(first),
        // The service may have packed or deleted something between its seal and its chains: what is wrong is looked at
        // again with the seal that is now the last, before saying it.
        Ok(_) | Err(_) => Ok(look()?),
    }
}

impl Look<'_> {
    fn at_storage(
        &self,
        storage: &Path,
        installation: &str,
        outside: Option<&Outside>,
    ) -> Result<Outcome, Refused> {
        let stream = SealStream::read(storage, self.schemas)?;
        let copied = outside.into_iter().flat_map(Outside::seals);
        let stored = stream.seals().map(|one| &one.seal);
        let seals = Seals::new(copied.chain(stored).cloned(), self.keys);
        let mut faults: Vec<Fault> = stream.fault(&seals, installation).into_iter().collect();
        let (of_chains, records) =
            check_chains(storage, stream.last(), &seals, installation, self.schemas)?;
        faults.extend(of_chains);

        let stored: Vec<&Sealed> = stream.seals().collect();
        let mut notes: Vec<Note> = stored
            .iter()
            .flat_map(|one| said_by(&one.seal, &seals))
            .collect();
        match outside {
            Some(outside) => {
                let looked = outside::check(outside, &seals, Some(&stored), installation);
                faults.extend(looked.faults);
                notes.extend(looked.notes);
            }
            None => notes.push(Note::new(Said::StorageOnly, &[])),
        }
        notes.extend(of_records(&records));
        let whole = Whole {
            from: records.first,
            until: stream.last().map(|seal| seal.at.clone()),
            // Those that no seal covers are told apart.
            records: records.count.saturating_sub(records.unsealed),
            seals: stored.len(),
        };
        Ok(whole.end(faults, notes))
    }

    fn at_outside(&self, outside: &Outside) -> Outcome {
        let seals = Seals::new(outside.seals().cloned(), self.keys);
        let installation = outside.installation.as_deref().unwrap_or_default();
        let Looked {
            faults,
            mut notes,
            last,
            records,
        } = outside::check(outside, &seals, None, installation);
        notes.extend(outside.seals().flat_map(|seal| said_by(seal, &seals)));
        notes.push(Note::new(Said::OutsideOnly, &[]));
        let whole = Whole {
            from: outside.seals().map(|seal| seal.at.clone()).min(),
            until: last.map(|last| last.at.clone()),
            records,
            seals: seals.count(),
        };
        whole.end(faults, notes)
    }
}

/// What `audit.ok` says. Without any seal, nothing is proved and it is not said.
struct Whole {
    from: Option<String>,
    until: Option<String>,
    records: u64,
    seals: usize,
}

impl Whole {
    /// With how it ended, and the notes in the order of TXT-3.
    fn end(self, faults: Vec<Fault>, mut notes: Vec<Note>) -> Outcome {
        let unsealed = notes.iter().any(|note| note.said == Said::Unsealed);
        notes.extend(match (self.from, self.until) {
            _ if !faults.is_empty() => {
                let count = faults.len().to_string();
                Some(Note::new(Said::Failed, &[("count", count)]))
            }
            (Some(from), Some(until)) => Some(Note::new(
                Said::Ok,
                &[
                    ("date", date(&from)),
                    ("until", date(&until)),
                    ("count", self.records.to_string()),
                    ("seals", self.seals.to_string()),
                ],
            )),
            // There are records, and no seal proves them yet.
            _ if unsealed => None,
            _ => Some(Note::new(Said::None, &[])),
        });
        notes.sort_by_key(|note| note.said);
        // Two copies of one seal say the same.
        notes.dedup();
        Outcome { faults, notes }
    }
}

/// The change of key and the restore that a seal says. One that is not believed says nothing.
pub(crate) fn said_by(seal: &Seal, seals: &Seals) -> Vec<Note> {
    if !seals.believes(seal) {
        return Vec::new();
    }
    let change = seal.kid_before.is_some().then(|| {
        let said = match seals.change(seal) {
            Change::Both => Said::KeyChanged,
            Change::OnlyNew => Said::KeyReplaced,
            Change::Unknown => Said::KeyUnknown,
        };
        of_seal(said, seal, Some(("kid", seal.kid.clone())))
    });
    change.into_iter().chain(restore_of(seal)).collect()
}

/// The restore of a seal. One that nobody made is a fault, and no note.
pub(crate) fn restore_of(seal: &Seal) -> Option<Note> {
    let restore = seal.restore.as_ref()?;
    // If the place answered and had no end, it was empty.
    let empty = restore.saw_everything.then_some(0);
    let outside = restore.outside.as_ref().map(|end| end.number).or(empty);
    match (restore.order, outside) {
        (RestoreOrder::Nobody, _) => None,
        (RestoreOrder::Joined, _) => Some(of_seal(Said::Joined, seal, None)),
        (RestoreOrder::Restored, Some(outside)) => {
            let outside = ("outside", outside.to_string());
            Some(of_seal(Said::Restored, seal, Some(outside)))
        }
        (RestoreOrder::Restored, None) => Some(of_seal(Said::RestoredUnknown, seal, None)),
    }
}

fn of_seal(said: Said, seal: &Seal, more: Option<(&'static str, String)>) -> Note {
    let mut values = vec![
        ("number", seal.number.to_string()),
        ("date", date(&seal.at)),
    ];
    values.extend(more);
    Note { said, values }
}

fn of_records(records: &Records) -> Vec<Note> {
    let mut notes = Vec::new();
    if records.unsealed > 0 {
        let values = [("count", records.unsealed.to_string())];
        notes.push(Note::new(Said::Unsealed, &values));
    }
    if let Some(first) = records.first.as_ref().filter(|_| records.expired) {
        notes.push(Note::new(Said::Expired, &[("date", date(first))]));
    }
    notes
}
