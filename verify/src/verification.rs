//! The record as a whole, by FMT-4.11.

use std::path::Path;

use crate::arguments::Order;
use crate::disk::Found;
use crate::fault::{Fault, Note, Said, date};
use crate::installation::{self, Stop};
use crate::outside::{self, Looked, Outside};
use crate::record::{Order as RestoreOrder, Seal};
use crate::schema::Schemas;
use crate::seals::Seals;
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
    let Found::Whole(installation) = installation::read(storage) else {
        return Err(Stop::Damaged("installation"));
    };
    let outside = outside.transpose()?;
    if let Some(outside) = &outside {
        outside.check_installation(&installation)?;
    }
    let first = look.at_storage(storage, &installation, outside.as_ref());
    if first.faults.is_empty() {
        return Ok(first);
    }
    // The service may have packed or deleted something between its seal and its chains: what is wrong is looked at again
    // with the seal that is now the last, before saying it.
    Ok(look.at_storage(storage, &installation, outside.as_ref()))
}

impl Look<'_> {
    fn at_storage(&self, storage: &Path, installation: &str, outside: Option<&Outside>) -> Outcome {
        let stream = SealStream::read(storage, self.schemas);
        let copied = outside.into_iter().flat_map(Outside::seals);
        let stored = stream.seals().map(|one| &one.seal);
        let seals = Seals::new(copied.chain(stored).cloned(), self.keys);
        let mut faults: Vec<Fault> = stream.fault(&seals, installation).into_iter().collect();
        let (of_chains, records) =
            check_chains(storage, stream.last(), &seals, installation, self.schemas);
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
        let last = stream.last().map(|seal| seal.at.clone());
        let whole = Whole {
            from: records.first,
            until: last.or(records.last),
            records: records.count,
            seals: stored.len(),
        };
        whole.end(faults, notes)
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
            seals: outside.seals().count(),
        };
        whole.end(faults, notes)
    }
}

/// What `audit.ok` says.
struct Whole {
    from: Option<String>,
    until: Option<String>,
    records: u64,
    seals: usize,
}

impl Whole {
    /// With how it ended, and the notes in the order of TXT-3.
    fn end(self, faults: Vec<Fault>, mut notes: Vec<Note>) -> Outcome {
        notes.push(match (self.from, self.until) {
            _ if !faults.is_empty() => {
                Note::new(Said::Failed, &[("count", faults.len().to_string())])
            }
            (Some(from), Some(until)) => Note::new(
                Said::Ok,
                &[
                    ("date", date(&from)),
                    ("until", date(&until)),
                    ("count", self.records.to_string()),
                    ("seals", self.seals.to_string()),
                ],
            ),
            _ => Note::new(Said::None, &[]),
        });
        notes.sort_by_key(|note| note.said);
        Outcome { faults, notes }
    }
}

/// The changes of key and the restores that a seal says. One that is not believed says nothing.
fn said_by(seal: &Seal, seals: &Seals) -> Vec<Note> {
    let mut notes = Vec::new();
    if !seals.believes(seal) {
        return notes;
    }
    let mut tell = |said: Said, more: Option<(&'static str, String)>| {
        let mut values = vec![
            ("number", seal.number.to_string()),
            ("date", date(&seal.at)),
        ];
        values.extend(more);
        notes.push(Note { said, values });
    };
    if seal.kid_before.is_some() {
        let said = if seals.is_change_by_both(seal) {
            Said::KeyChanged
        } else {
            Said::KeyReplaced
        };
        tell(said, Some(("kid", seal.kid.clone())));
    }
    if seal.has_order(RestoreOrder::Joined) {
        tell(Said::Joined, None);
    } else if seal.has_order(RestoreOrder::Restored) {
        match seal.outside() {
            Some(end) => tell(Said::Restored, Some(("outside", end.number.to_string()))),
            None => tell(Said::RestoredUnknown, None),
        }
    }
    notes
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
