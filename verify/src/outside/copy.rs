//! What a file of the outside place holds (FMT-4.5).

use std::rc::Rc;

use serde_json::Value;

use crate::canonical;
use crate::hash::Hash;
use crate::record::{Event, Line, Seal, text};
use crate::schema::{Schemas, admits};

/// What its lines are.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum List {
    /// The whole list of heads.
    Whole,
    /// What changed since the file of the seal before.
    Changes,
    /// The storage no longer had it.
    None,
}

pub(super) struct Copy {
    pub(super) seal: Rc<Seal>,
    /// The hash of the event of the seal, and the replica that wrote it.
    pub(super) event: Hash,
    pub(super) replica: String,
    pub(super) list: List,
    pub(super) lines: Vec<Line>,
    pub(super) left: Vec<Line>,
    /// Whether it brings events of `authority`, and of `removals`.
    authority: bool,
    removals: bool,
}

impl Copy {
    /// Nothing, if it is not in canonical form or does not have that of its schemas.
    pub(super) fn read(bytes: &[u8], schemas: &Schemas) -> Option<Self> {
        let document = canonical::read(bytes)?;
        if !admits(&schemas.outside_seal, &document) {
            return None;
        }
        let event = Event::read(document.get("seal")?, schemas)?;
        let lines = |name: &str| -> Option<Vec<Line>> {
            let lines = document.get(name).and_then(Value::as_array)?;
            lines.iter().map(Line::read).collect()
        };
        let is_empty = |name: &str| Some(document.get(name)?.as_array()?.is_empty());
        Some(Self {
            seal: Rc::new(Seal::read(&event.body, schemas)?),
            event: event.hash,
            replica: event.replica,
            list: match text(&document, "list")?.as_str() {
                "whole" => List::Whole,
                "changes" => List::Changes,
                _ => List::None,
            },
            lines: lines("lines")?,
            left: lines("left")?,
            authority: !is_empty("authority")?,
            removals: !is_empty("removals")?,
        })
    }

    /// Whether it brings events of a stream that its seal says that does not exist.
    pub(super) fn brings_more(&self) -> bool {
        self.authority && !self.seal.has_authority || self.removals && !self.seal.has_removals
    }
}
