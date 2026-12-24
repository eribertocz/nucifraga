//! The suite is worth what it notices: here a store breaks one promise each time.

use std::sync::atomic::{AtomicUsize, Ordering};

use nucifraga_contracts::Hash;

use super::store;
use crate::doubles::suite::{Broken, CASES};
use crate::doubles::{FixedClock, MemoryStore};
use crate::{
    Appended, Batch, Blob, Content, Event, EventNumber, Kept, Known, Owner, PersonalKey, Store,
    StoreFailure, StreamName,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Fault {
    WritesAnywhere,
    ReadsAll,
    TakesAnySize,
    MixesStreams,
    ForgetsToDelete,
    SharesBlobs,
    KeepsThings,
    DestroysNothing,
    WritesLate,
    NeverComesBack,
    /// The disk stops answering after so many calls.
    FailsAfter(usize),
}

struct BrokenStore {
    store: MemoryStore<FixedClock>,
    fault: Fault,
    calls: AtomicUsize,
}

impl BrokenStore {
    fn new(fault: Fault) -> Self {
        Self {
            store: store(),
            fault,
            calls: AtomicUsize::new(0),
        }
    }

    fn answers(&self) -> Result<(), StoreFailure> {
        let before = self.calls.fetch_add(1, Ordering::Relaxed);
        match self.fault {
            Fault::FailsAfter(calls) if before >= calls => Err(StoreFailure::Unavailable),
            _ => Ok(()),
        }
    }

    fn has(&self, fault: Fault) -> bool {
        self.fault == fault
    }

    /// The owner under whom it really writes.
    fn owner(&self, owner: &Owner) -> Owner {
        match owner {
            // It loses which thing it is, so it does not see that the key of that thing was destroyed.
            Owner::Person(key) if self.has(Fault::WritesLate) => Owner::Person(PersonalKey {
                person: key.person.clone(),
                thing: None,
            }),
            _ if self.has(Fault::SharesBlobs) => Owner::Nobody,
            owner => owner.clone(),
        }
    }
}

impl Store for BrokenStore {
    fn read(&self, stream: &StreamName, after: Known) -> Result<Vec<Event>, StoreFailure> {
        self.answers()?;
        let events = self.store.read(stream, after)?;
        if self.has(Fault::ReadsAll) && !events.is_empty() {
            return self.store.read(stream, Known::Nothing);
        }
        Ok(events)
    }

    fn append(&self, batch: &Batch) -> Result<Appended, StoreFailure> {
        self.answers()?;
        let mut batch = batch.clone();
        batch.owner = self.owner(&batch.owner);
        match self.store.append(&batch) {
            Err(StoreFailure::TooLarge) if self.has(Fault::TakesAnySize) => {
                Ok(Appended::Written(EventNumber::new(1).unwrap()))
            }
            Ok(Appended::EndsElsewhere) if self.has(Fault::WritesAnywhere) => {
                let events = self.store.read(&batch.stream, Known::Nothing)?;
                let last = events.last().map(|event| event.number);
                batch.after = last.map_or(Known::Nothing, Known::UpTo);
                self.store.append(&batch)
            }
            Ok(Appended::Written(number))
                if self.has(Fault::NeverComesBack) && number.get() == 2 =>
            {
                Ok(Appended::KeyDestroyed)
            }
            appended => appended,
        }
    }

    fn delete(&self, stream: &StreamName) -> Result<(), StoreFailure> {
        self.answers()?;
        if self.has(Fault::ForgetsToDelete) {
            return Ok(());
        }
        self.store.delete(stream)
    }

    fn keep(&self, blob: Blob<'_>) -> Result<Kept, StoreFailure> {
        self.answers()?;
        let owner = &self.owner(blob.owner);
        self.store.keep(Blob { owner, ..blob })
    }

    fn blob(
        &self,
        stream: &StreamName,
        name: &Hash,
    ) -> Result<Option<Content<Vec<u8>>>, StoreFailure> {
        self.answers()?;
        let found = self.store.blob(stream, name)?;
        if self.has(Fault::MixesStreams) && found.is_none() {
            return Ok(Some(Content::Destroyed));
        }
        Ok(found)
    }

    fn destroy(&self, key: &PersonalKey) -> Result<(), StoreFailure> {
        self.answers()?;
        let is_person = key.thing.is_none();
        if self.has(Fault::DestroysNothing) || (self.has(Fault::KeepsThings) && is_person) {
            return Ok(());
        }
        self.store.destroy(key)
    }
}

#[test]
fn sto_1_1_the_suite_notices_a_store_that_breaks_a_promise() {
    for (fault, noticed_by) in [
        (Fault::WritesAnywhere, "only at its end"),
        (Fault::ReadsAll, "from where it is known"),
        (Fault::TakesAnySize, "too large"),
        (Fault::MixesStreams, "of one stream"),
        (Fault::ForgetsToDelete, "deleted with its blobs"),
        (Fault::SharesBlobs, "two owners"),
        (Fault::DestroysNothing, "closes only that thing"),
        (Fault::KeepsThings, "closes their things"),
        (Fault::WritesLate, "with a destroyed key"),
        (Fault::NeverComesBack, "with a destroyed key"),
    ] {
        let (_, case) = CASES
            .iter()
            .find(|(name, _)| name.contains(noticed_by))
            .unwrap();
        let broken = BrokenStore::new(fault);
        let answer = case(&broken);
        assert!(
            matches!(answer, Err(Broken::Promise(_))),
            "{fault:?}: {answer:?}"
        );
    }
}

/// A failure of the store comes out of each case as it is, wherever it happens.
#[test]
fn sto_1_1_the_suite_tells_a_store_that_fails_from_one_that_breaks_a_promise() {
    for (name, case) in CASES {
        let whole = BrokenStore::new(Fault::FailsAfter(usize::MAX));
        assert_eq!(case(&whole), Ok(()), "{name}");
        for calls in 0..whole.calls.into_inner() {
            let answer = case(&BrokenStore::new(Fault::FailsAfter(calls)));
            assert!(answer.is_err(), "{name}, after {calls} calls");
            let is_told = answer == Err(Broken::Failed(StoreFailure::Unavailable));
            // The case of what is too large, and the last one of the blobs, look at the failure themselves.
            assert!(
                is_told || matches!(answer, Err(Broken::Promise(_))),
                "{name}"
            );
        }
    }
}
