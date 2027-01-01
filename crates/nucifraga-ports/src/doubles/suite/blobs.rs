//! Blobs (STO-1.2, FMT-3.4).

use super::tried::{Read, Tried, Who};
use super::{Broken, equal};
use crate::Store;

fn readable() -> Option<Read> {
    Some(Some("a".to_owned()))
}

pub(super) fn of_one_stream(store: &dyn Store) -> Result<(), Broken> {
    let store = Tried(store);
    for _ in ["the first time", "again"] {
        let name = store.keep("one-stream", Who::Company, "a")?;
        let read = store.blob("one-stream", name.as_ref())?;
        equal(
            &read,
            &readable(),
            "a blob is read by its stream, also if it was kept twice",
        )?;
        let other = store.blob("another-stream", name.as_ref())?;
        equal(&other, &None, "a blob is only of its stream")?;
    }
    Ok(())
}

pub(super) fn deleted_with_its_stream(store: &dyn Store) -> Result<(), Broken> {
    let store = Tried(store);
    let streams = ["gone", "stays"];
    let mut names = Vec::new();
    for stream in streams {
        store.append(stream, 0, Who::Company, &["a"])?;
        names.push(store.keep(stream, Who::Company, "a")?);
    }
    for _ in ["the first time", "again"] {
        store.delete("gone")?;
    }
    for ((stream, name), stays) in streams.iter().zip(names).zip([None, Some(())]) {
        let promise = "a stream is deleted with its blobs, and no other";
        equal(&store.said(stream)?.len(), &stays.iter().count(), promise)?;
        let read = store.blob(stream, name.as_ref())?;
        equal(&read, &stays.and_then(|()| readable()), promise)?;
    }
    Ok(())
}

pub(super) fn deleted_alone(store: &dyn Store) -> Result<(), Broken> {
    let store = Tried(store);
    let stream = "loses-a-blob";
    store.append(stream, 0, Who::Company, &["a"])?;
    let gone = store.keep(stream, Who::Company, "b")?;
    let stays = store.keep(stream, Who::Company, "a")?;
    let of_another = store.keep("loses-none", Who::Company, "b")?;
    let promise = "a blob is deleted, and nothing else";
    for _ in ["the first time", "again"] {
        store.delete_blob(stream, gone.as_ref())?;
        equal(&store.blob(stream, gone.as_ref())?, &None, promise)?;
    }
    equal(&store.blob(stream, stays.as_ref())?, &readable(), promise)?;
    let kept = store.blob("loses-none", of_another.as_ref())?;
    equal(&kept.is_some(), &true, promise)?;
    equal(&store.said(stream)?.len(), &1, promise)
}
