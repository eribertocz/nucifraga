//! How a stream is followed while somebody may write in it, and what is damaged in it (STO-4.1, STO-4.12).

use std::collections::BTreeSet;

use nucifraga_contracts::types::stored_event_1::{StoredEvent, StoredEventBody};
use nucifraga_ports::{EventNumber, StoreFailure, StreamName};

use crate::batch::End;
use crate::layout::{self, KeyPath};
use crate::objects::{Held, Listed, Look, Object};
use crate::reading::batch_of;
use crate::refusal::is_strange;

impl Look<'_> {
    /// The batches of a stream. They are followed by their numbers, because a list of the folder could be read while somebody
    /// writes there. Where that ends, the folder says whether there are more.
    ///
    /// # Errors
    ///
    /// Those of `first_level`.
    pub(crate) fn stream<E: From<StoreFailure>>(
        &mut self,
        stream: &StreamName,
        see: &mut impl FnMut(Object) -> Result<(), E>,
    ) -> Result<(), E> {
        let folder = layout::stream(stream);
        let mut walk = Walk::new(stream);
        let looked = self.files.has_folder(&folder);
        if looked.is_err_and(|failure| is_strange(&failure))
            && let Listed::Strange(held) = self.names(&folder)?
        {
            return see(walk.object(folder, held));
        }
        loop {
            // Twice, because it may come to be there while the folder is looked at.
            if self.next(&mut walk, see)? != Seen::Nothing {
                continue;
            }
            let listed = match self.names(&folder)? {
                Listed::Names(names) => names,
                // It was a folder a moment ago.
                Listed::Strange(_) | Listed::Refused => {
                    if self.is_given_unlisted(&mut walk, see)? {
                        continue;
                    }
                    return Ok(());
                }
            };
            if self.next(&mut walk, see)? != Seen::Nothing {
                continue;
            }
            let listed = listed.iter();
            let listed = listed.filter_map(|name| layout::number_of_batch(name));
            let unseen = listed.filter(|from| !walk.seen.contains(from)).collect();
            if !self.unseen(&mut walk, unseen, see)? {
                return Ok(());
            }
        }
    }

    /// Whether the disk gives the next batch of a folder that it does not list, so that nobody says whether it is there. What
    /// was refused last is already told, and with it that nobody knows what comes after it: only what the disk gives makes the
    /// look go on.
    fn is_given_unlisted<E: From<StoreFailure>>(
        &mut self,
        walk: &mut Walk<'_>,
        see: &mut impl FnMut(Object) -> Result<(), E>,
    ) -> Result<bool, E> {
        if walk.is_refused {
            return Ok(false);
        }
        let expected = walk.expected();
        let seen = match expected {
            Some(from) => self.batch(walk, from, see)?,
            None => Seen::Nothing,
        };
        if seen == Seen::Nothing {
            see(walk.object(walk.path(expected), Held::Refused))?;
        }
        Ok(seen == Seen::Something)
    }

    /// Goes on with what the folder says and nobody has seen. It gives whether there is something.
    fn unseen<E: From<StoreFailure>>(
        &mut self,
        walk: &mut Walk<'_>,
        unseen: Vec<EventNumber>,
        see: &mut impl FnMut(Object) -> Result<(), E>,
    ) -> Result<bool, E> {
        if let Some(hole) = walk.next()
            && unseen.iter().any(|from| *from > hole)
        {
            see(walk.object(walk.path(hole), Held::Missing))?;
            walk.pass(hole, None);
            return Ok(true);
        }
        // Those that no other one leads to.
        let from = unseen.into_iter().find(|from| walk.next() != Some(*from));
        if let Some(from) = from {
            self.batch(walk, from, see)?;
        }
        Ok(from.is_some())
    }

    /// The batch that follows, if it is known which one it is and it is there.
    fn next<E: From<StoreFailure>>(
        &mut self,
        walk: &mut Walk<'_>,
        see: &mut impl FnMut(Object) -> Result<(), E>,
    ) -> Result<Seen, E> {
        match walk.next() {
            Some(from) => self.batch(walk, from, see),
            None => Ok(Seen::Nothing),
        }
    }

    /// What there is there.
    fn batch<E: From<StoreFailure>>(
        &mut self,
        walk: &mut Walk<'_>,
        from: EventNumber,
        see: &mut impl FnMut(Object) -> Result<(), E>,
    ) -> Result<Seen, E> {
        let (stream, path) = (walk.stream, walk.path(from));
        let read = self.read(&layout::stream(stream), &layout::batch(from))?;
        let is_late = walk.is_late(from);
        let mut end = None;
        let held = match read {
            Held::Missing => {
                if walk.next() != Some(from) {
                    walk.seen.insert(from);
                }
                return Ok(Seen::Nothing);
            }
            Held::Whole(object) => match batch_of(stream, from, &object, walk.end.as_ref()) {
                Some((events, new)) if !is_late => {
                    self.name_keys(stream, keys_of(&events))?;
                    end = Some(new);
                    Held::Whole(object)
                }
                // What comes after it is not to be blamed for not following it.
                _ => Held::Damaged(object),
            },
            held => held,
        };
        walk.is_refused = held == Held::Refused;
        see(walk.object(path, held))?;
        walk.pass(from, end);
        Ok(if walk.is_refused {
            Seen::Refused
        } else {
            Seen::Something
        })
    }
}

/// What there was in the place of a batch.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Seen {
    Nothing,
    /// The disk does not say it.
    Refused,
    /// A batch, or something that is wrong.
    Something,
}

/// Where whoever follows a stream is.
struct Walk<'a> {
    stream: &'a StreamName,
    /// What the next batch has to follow. Before the first one there is nothing, and after one that is not there or that says nothing, nobody knows it.
    end: Option<End>,
    /// The greatest batch that was seen, or was missed.
    last: Option<EventNumber>,
    seen: BTreeSet<EventNumber>,
    /// Whether the disk refused the last one that was looked at.
    is_refused: bool,
}

impl<'a> Walk<'a> {
    fn new(stream: &'a StreamName) -> Self {
        Self {
            stream,
            end: None,
            last: None,
            seen: BTreeSet::new(),
            is_refused: false,
        }
    }

    fn next(&self) -> Option<EventNumber> {
        match &self.end {
            Some(end) => end.next().ok(),
            None if self.last.is_none() => EventNumber::new(1).ok(),
            None => None,
        }
    }

    /// The number of the next batch or, if nobody knows it, the first one that it may have.
    fn expected(&self) -> Option<EventNumber> {
        let after_last = || EventNumber::new(self.last?.get().saturating_add(1)).ok();
        self.next().or_else(after_last)
    }

    fn path(&self, from: impl Into<Option<EventNumber>>) -> String {
        let folder = layout::stream(self.stream);
        match from.into() {
            Some(from) => format!("{folder}/{}", layout::batch(from)),
            None => folder,
        }
    }

    fn object(&self, path: String, held: Held) -> Object {
        Object::of(vec![self.stream.clone()], path, held)
    }

    /// Whether what goes before it says that it should not be there.
    fn is_late(&self, from: EventNumber) -> bool {
        self.last.is_some_and(|last| from < last) || self.next().is_some_and(|next| from < next)
    }

    /// One that is late changes nothing.
    fn pass(&mut self, from: EventNumber, end: Option<End>) {
        if !self.is_late(from) {
            self.last = Some(from);
            self.end = end;
        }
        self.seen.insert(from);
    }
}

fn keys_of(events: &[StoredEvent]) -> BTreeSet<KeyPath> {
    let keys = events.iter().filter_map(|event| match &event.body {
        StoredEventBody::Encrypted(body) => Some(body.key.clone()),
        StoredEventBody::Clear(_) => None,
    });
    keys.collect()
}
