//! Keys that are destroyed (STO-3.5, STO-3.7, FMT-5.8).

use super::tried::{Answer, Tried, Who};
use super::{Broken, equal};
use crate::Store;

/// Writes an event and a blob, destroys a key, and looks at whether it took both or none.
fn destroy_after_writing(
    store: &Tried<'_>,
    stream: &str,
    who: Who,
    (person, thing): (&str, Option<&str>),
    expected: Taken,
) -> Result<(), Broken> {
    store.append(stream, 0, who, &["a"])?;
    let name = store.keep(stream, who, "a")?;
    store.destroy(person, thing)?;
    let left = match expected {
        Taken::Yes => None,
        Taken::No => Some("a".to_owned()),
    };
    let promise = "a key takes the events and the blobs that it closes, and nothing else";
    equal(
        &store.blob(stream, name.as_ref())?,
        &Some(left.clone()),
        promise,
    )?;
    equal(&store.said(stream)?[..], &[left], promise)
}

pub(super) fn of_one_owner(store: &dyn Store) -> Result<(), Broken> {
    let store = Tried(store);
    let mut names = Vec::new();
    for who in [Who::Person("one"), Who::Person("another"), Who::Company] {
        names.push(store.keep("one-owner", who, "a")?);
    }
    store.destroy("one", None)?;
    for (name, expected) in names.iter().zip([None, Some("a"), Some("a")]) {
        let read = store.blob("one-owner", name.as_ref())?;
        equal(
            &read,
            &Some(expected.map(str::to_owned)),
            "each owner has their own, also with the same bytes",
        )?;
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum Taken {
    Yes,
    No,
}

pub(super) fn of_a_thing(store: &dyn Store) -> Result<(), Broken> {
    for (stream, who, person, taken) in [
        ("thing-nobody", Who::Nobody, "t1", Taken::No),
        ("thing-company", Who::Company, "t2", Taken::No),
        ("thing-person", Who::Person("t3"), "t3", Taken::No),
        ("thing-other", Who::Thing("t4", "other"), "t4", Taken::No),
        (
            "thing-of-another",
            Who::Thing("t5", "thing"),
            "t6",
            Taken::No,
        ),
        ("thing-itself", Who::Thing("t7", "thing"), "t7", Taken::Yes),
    ] {
        destroy_after_writing(&Tried(store), stream, who, (person, Some("thing")), taken)?;
    }
    Ok(())
}

/// Only the key of the person is destroyed, and never before that of the thing.
pub(super) fn of_a_person(store: &dyn Store) -> Result<(), Broken> {
    for (stream, who, person, taken) in [
        ("person-thing", Who::Thing("p1", "thing"), "p1", Taken::Yes),
        ("person-own", Who::Person("p2"), "p2", Taken::Yes),
        ("person-another", Who::Thing("p3", "thing"), "p4", Taken::No),
        ("person-company", Who::Company, "p5", Taken::No),
    ] {
        destroy_after_writing(&Tried(store), stream, who, (person, None), taken)?;
    }
    Ok(())
}

/// Whoever comes late with something of a thing writes nothing. A person may come back, with another key.
pub(super) fn destroyed(store: &dyn Store) -> Result<(), Broken> {
    let store = Tried(store);
    for (stream, who, key, answer, after) in [
        (
            "late",
            Who::Thing("d1", "thing"),
            ("d1", Some("thing")),
            Answer::KeyDestroyed,
            &[None][..],
        ),
        (
            "late-person",
            Who::Thing("d2", "thing"),
            ("d2", None),
            Answer::KeyDestroyed,
            &[None],
        ),
        (
            "back",
            Who::Person("d3"),
            ("d3", None),
            Answer::Written(2),
            &[None, Some("b".to_owned())],
        ),
    ] {
        destroy_after_writing(&store, stream, who, key, Taken::Yes)?;
        let promise = "with a destroyed key nothing is written, and it is said";
        equal(&store.append(stream, 1, who, &["b"])?, &answer, promise)?;
        equal(&store.said(stream)?[..], after, promise)?;
        let name = store.keep(stream, who, "b")?;
        equal(&name.is_none(), &(answer == Answer::KeyDestroyed), promise)?;
    }
    without_its_stream(&store)
}

/// A key does not go with the stream that it closed, so it is still there to be destroyed with that of the person.
fn without_its_stream(store: &Tried<'_>) -> Result<(), Broken> {
    let who = Who::Thing("d4", "thing");
    store.append("deleted-before", 0, who, &["a"])?;
    store.delete("deleted-before")?;
    store.destroy("d4", None)?;
    let answer = store.append("deleted-before", 0, who, &["b"])?;
    let promise = "the key of a person takes those of their things, also without a stream";
    equal(&answer, &Answer::KeyDestroyed, promise)
}

/// It takes its place all the same: whoever writes later comes late too.
pub(super) fn never_made(store: &dyn Store) -> Result<(), Broken> {
    let store = Tried(store);
    let who = Who::Thing("n1", "thing");
    store.destroy("n1", Some("thing"))?;
    let promise = "a key that was destroyed before it was made is never made";
    let answer = store.append("never-made", 0, who, &["a"])?;
    equal(&answer, &Answer::KeyDestroyed, promise)?;
    equal(&store.keep("never-made", who, "a")?, &None, promise)?;
    equal(&store.said("never-made")?.len(), &0, promise)
}
