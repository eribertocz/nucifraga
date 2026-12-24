//! Streams (STO-1.2, FMT-3.2).

use super::tried::{Answer, Tried, Who};
use super::{Broken, equal};
use crate::{Store, StoreFailure};

pub(super) fn only_at_the_end(store: &dyn Store) -> Result<(), Broken> {
    let store = Tried(store);
    for (after, said, expected) in [
        (1, &["a"][..], Answer::EndsElsewhere),
        (0, &["b", "c"], Answer::Written(2)),
        (0, &["d"], Answer::EndsElsewhere),
        (1, &["e"], Answer::EndsElsewhere),
        (3, &["f"], Answer::EndsElsewhere),
        (2, &["g"], Answer::Written(3)),
    ] {
        let answer = store.append("only-at-the-end", after, Who::Company, said)?;
        equal(&answer, &expected, "a batch goes only after the last event")?;
    }
    let written = ["b", "c", "g"].map(|text| Some(text.to_owned()));
    let said = store.said("only-at-the-end")?;
    equal(&said[..], &written, "only what was confirmed is there")
}

pub(super) fn from_what_is_known(store: &dyn Store) -> Result<(), Broken> {
    let store = Tried(store);
    store.append("known", 0, Who::Nobody, &["a", "b"])?;
    for (stream, after, expected) in [
        ("known", 1, &[2][..]),
        ("known", 2, &[]),
        ("never-written", 0, &[]),
    ] {
        let numbers = store.numbers(stream, after)?;
        equal(
            &numbers[..],
            expected,
            "it gives what follows what is known",
        )?;
    }
    Ok(())
}

/// Far from the limits, because each store has its own form of what it writes.
pub(super) fn too_large(store: &dyn Store) -> Result<(), Broken> {
    let store = Tried(store);
    let [event, part, good] = [1 << 20, 20_000, 500_000].map(|length| "a".repeat(length));
    let refused = Err(Broken::Failed(StoreFailure::TooLarge));
    for (said, expected) in [
        (vec![event.as_str()], &refused),
        (vec![part.as_str(); 500], &refused),
        (vec![good.as_str()], &Ok(Answer::Written(1))),
    ] {
        let answer = store.append("too-large", 0, Who::Company, &said);
        equal(
            &answer,
            expected,
            "an event has 1 MiB at most, and a batch 8 MiB",
        )?;
    }
    Ok(())
}
