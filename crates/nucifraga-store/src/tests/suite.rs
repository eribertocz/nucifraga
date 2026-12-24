//! The suite of the port, over the directory (STO-1.1). The cases of keys wait for the keys.

use std::sync::Barrier;

use nucifraga_contracts::Hash;
use nucifraga_contracts::types::stored_event_1::StoredEventBody;
use nucifraga_contracts::{Code, List};
use nucifraga_ports::doubles::suite::CASES_WITHOUT_KEYS;
use nucifraga_ports::{
    Appended, Batch, Blob, Content, Event, EventNumber, Kept, Known, PersonalKey, Store,
    StoreFailure, StreamName,
};

use super::invented::{Scratch, append, open, said, stream, written};
use crate::{ClosedEvent, Directory, OpenFailure};

/// A store that closes nothing, whoever the owner is.
struct ClearStore(Directory);

impl Store for ClearStore {
    fn read(&self, stream: &StreamName, after: Known) -> Result<Vec<Event>, StoreFailure> {
        let events = self.0.read(stream, after)?.into_iter();
        let events = events.map(|event| Event {
            number: event.n,
            at: event.at,
            replica: event.replica,
            schema_version: event.schema_version,
            body: match event.body {
                StoredEventBody::Clear(body) => Content::Readable(body),
                StoredEventBody::Encrypted(_) => Content::Destroyed,
            },
        });
        Ok(events.collect())
    }

    fn append(&self, batch: &Batch) -> Result<Appended, StoreFailure> {
        let events = batch.events.items().iter().map(|event| ClosedEvent {
            schema_version: event.schema_version,
            body: StoredEventBody::Clear(event.body.clone()),
        });
        let events = List::new(events.collect()).unwrap();
        self.0
            .append(&batch.stream, batch.after, batch.room, &events)
    }

    fn delete(&self, stream: &StreamName) -> Result<(), StoreFailure> {
        self.0.delete(stream)
    }

    fn keep(&self, blob: Blob<'_>) -> Result<Kept, StoreFailure> {
        self.0
            .keep(blob.stream, blob.room, blob.content)
            .map(Kept::As)
    }

    fn blob(
        &self,
        stream: &StreamName,
        name: &Hash,
    ) -> Result<Option<Content<Vec<u8>>>, StoreFailure> {
        Ok(self.0.blob(stream, name)?.map(Content::Readable))
    }

    fn destroy(&self, _: &PersonalKey) -> Result<(), StoreFailure> {
        panic!("no case without keys destroys one")
    }
}

#[test]
fn sto_1_1_the_directory_passes_the_cases_of_the_port_that_need_no_key() {
    let scratch = Scratch::new();
    let store = ClearStore(open(scratch.path()).unwrap());
    for (name, case) in CASES_WITHOUT_KEYS {
        assert_eq!(case(&store), Ok(()), "{name}");
    }
}

#[test]
fn sto_1_2_of_two_writers_of_the_same_event_one_wins() {
    let scratch = Scratch::new();
    let directory = open(scratch.path()).unwrap();
    written(&directory, "m1", 0, &["1", "2", "3", "4", "5", "6", "7"]);
    let both = Barrier::new(2);
    let write = |text| {
        both.wait();
        append(&directory, "m1", 7, &[text]).unwrap()
    };
    let answers = std::thread::scope(|threads| {
        let writers = ["one", "other"].map(|text| threads.spawn(move || write(text)));
        writers.map(|writer| writer.join().unwrap())
    });
    let eighth = Appended::Written(EventNumber::new(8).unwrap());
    let (winner, loser) = match answers {
        [first, Appended::EndsElsewhere] => (first, "one"),
        [Appended::EndsElsewhere, second] => (second, "other"),
        answers => panic!("{answers:?}"),
    };
    assert_eq!(winner, eighth);
    assert_eq!(said(&directory, "m1").unwrap()[7..], [loser]);
}

#[test]
fn sto_1_2_an_event_is_created_only_after_the_one_before_it() {
    let scratch = Scratch::new();
    let directory = open(scratch.path()).unwrap();
    written(&directory, "m1", 0, &["1", "2", "3", "4", "5", "6", "7"]);
    let answer = append(&directory, "m1", 8, &["9"]).unwrap();
    assert_eq!(answer, Appended::EndsElsewhere);
    assert_eq!(said(&directory, "m1").unwrap().len(), 7);
    let answer = append(&directory, "m2", 1, &["2"]).unwrap();
    assert_eq!(answer, Appended::EndsElsewhere);
    assert_eq!(directory.delete(&stream("m2")), Ok(()));
}

#[test]
fn eng_1_4_every_failure_of_opening_has_its_code() {
    let damaged = StoreFailure::Damaged(crate::layout::path("format"));
    for (failure, code) in [
        (OpenFailure::Locked, Code::StoLocked),
        (OpenFailure::Newer, Code::DelStateNewer),
        (damaged.into(), Code::StoDamaged),
        (StoreFailure::Unavailable.into(), Code::StoUnavailable),
    ] {
        assert_eq!(failure.code(), code);
    }
}
