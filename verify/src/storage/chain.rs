//! One chain of `audit` (the fourth part of FMT-4.11).

use super::place;
use crate::fault::Fault;
use crate::hash::Hash;
use crate::record::{Event, Line, text};
use crate::schema::{Schemas, admits};
use crate::stream::{Item, Stored};

/// What a chain is compared with.
pub(super) struct Chain<'a> {
    pub(super) name: &'a str,
    pub(super) path: &'a str,
    pub(super) installation: &'a str,
    /// What the last seal says of it, and whether it had ended.
    pub(super) end: Option<&'a (Line, bool)>,
    /// Whether the last seal names every chain that there was, so that one without `end` is new.
    pub(super) whole: bool,
    pub(super) schemas: &'a Schemas,
}

/// What a chain without faults says.
pub(super) struct Told {
    pub(super) count: u64,
    pub(super) unsealed: u64,
    pub(super) first: String,
    pub(super) last: String,
    pub(super) expired: bool,
}

/// Where the reading of a chain is.
struct Reached {
    n: u64,
    previous: Option<Hash>,
    stopped: bool,
}

impl Chain<'_> {
    /// The first thing broken, or what it says. Nothing, if it holds no event and no seal names it: it is no chain yet.
    pub(super) fn check(&self, items: &[Item]) -> Result<Option<Told>, Fault> {
        let Some(first) = items.first() else {
            return match self.end {
                Some(_) => Err(Fault::missing(self.path)),
                None => Ok(None),
            };
        };
        let begins = self.beginning(first, items)?;
        let mut reached = Reached {
            n: begins,
            previous: None,
            stopped: false,
        };
        let mut instants: Vec<&str> = Vec::new();
        for item in items {
            let event = self.next(item, items, &mut reached)?;
            instants.push(&event.at);
        }
        self.check_end(reached.n)?;
        let after = self.end.map_or(begins, |(end, _)| end.n.saturating_add(1));
        Ok(Some(Told {
            count: reached.n.saturating_sub(begins),
            unsealed: if self.whole || self.end.is_some() {
                reached.n.saturating_sub(after)
            } else {
                0
            },
            first: instants
                .iter()
                .min()
                .copied()
                .unwrap_or_default()
                .to_owned(),
            last: instants
                .iter()
                .max()
                .copied()
                .unwrap_or_default()
                .to_owned(),
            expired: begins > 1,
        }))
    }

    /// The number of its first event. It fails if the seal says that it begins before.
    fn beginning(&self, first: &Item, items: &[Item]) -> Result<u64, Fault> {
        let n = match first {
            Item::Damaged { path, from } => from.ok_or_else(|| Fault::altered(path))?,
            Item::Stored(Stored { n, .. }) => n.unwrap_or(1),
        };
        let asked = match self.end {
            Some((end, _)) => end.first,
            None if self.whole => 1,
            None => n,
        };
        if n > asked {
            let here = place(self.path, asked);
            return Err(if holds(items, asked) {
                Fault::altered(here)
            } else {
                Fault::missing(here)
            });
        }
        Ok(n)
    }

    /// The event that has to be in this place, after the one before.
    fn next<'a>(
        &self,
        item: &'a Item,
        items: &[Item],
        reached: &mut Reached,
    ) -> Result<&'a Event, Fault> {
        let n = reached.n;
        let here = place(self.path, n);
        let says = match item {
            Item::Damaged { from, .. } => *from,
            Item::Stored(stored) => stored.n,
        };
        if says.is_some_and(|says| says > n) && !holds(items, n) {
            return Err(Fault::missing(here));
        }
        let stored = match item {
            Item::Damaged { path, .. } => return Err(Fault::altered(path)),
            Item::Stored(stored) => stored,
        };
        let event = stored.event.as_ref().filter(|event| {
            let follows = match reached.previous {
                Some(previous) => event.previous == previous,
                None => n > 1 || self.begins_well(event),
            };
            event.n == n
                && !stored.misnamed
                && !reached.stopped
                && follows
                && (event.kind.as_str(), event.replica.as_str()) == ("audit", self.name)
                && self.has_form(event)
        });
        let event = event.ok_or_else(|| Fault::altered(&here))?;
        let sealed = self.end.filter(|(end, _)| end.n == n);
        if sealed.is_some_and(|(end, _)| end.hash != event.hash) {
            return Err(Fault::altered(here));
        }
        *reached = Reached {
            n: n.saturating_add(1),
            previous: Some(event.hash),
            stopped: text(&event.body, "act").as_deref() == Some("service.stopped"),
        };
        Ok(event)
    }

    /// The body of the first event is the start of the chain, whose hash is its `previous` (FMT-4.1).
    fn begins_well(&self, event: &Event) -> bool {
        Hash::of_document(&event.body) == Some(event.previous)
            && text(&event.body, "installation").as_deref() == Some(self.installation)
            && text(&event.body, "replica").as_deref() == Some(self.name)
    }

    fn has_form(&self, event: &Event) -> bool {
        let schema = if event.n == 1 {
            &self.schemas.audit_start
        } else {
            &self.schemas.audit_record
        };
        admits(schema, &event.body)
    }

    /// `n` is the number that would come now.
    fn check_end(&self, n: u64) -> Result<(), Fault> {
        match self.end {
            Some((end, _)) if n <= end.n => Err(Fault::missing(place(self.path, n))),
            Some((end, true)) if n.saturating_sub(1) > end.n => {
                Err(Fault::altered(place(self.path, end.n.saturating_add(1))))
            }
            _ => Ok(()),
        }
    }
}

/// Whether the event of this number is anywhere in the chain.
fn holds(items: &[Item], number: u64) -> bool {
    let is_this = |item: &Item| matches!(item, Item::Stored(stored) if stored.n == Some(number));
    items.iter().any(is_this)
}
