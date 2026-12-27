//! What the service says in its log, with the texts of a language.

use std::path::Path;

use nucifraga_api::MOST_CONNECTIONS;
use nucifraga_contracts::{Code, Word};
use nucifraga_ports::StoreFailure;

use crate::answer::{Fault, Faults};
use crate::broken::Broken;
use crate::restore::REPLACED;
use crate::storage::{damaged, in_the_way, unavailable};
use crate::texts::{Catalog, Language, Value};

/// Says things in the log.
pub(crate) struct Voice(Catalog);

impl Voice {
    /// # Errors
    ///
    /// The catalog that the program carries is broken.
    pub(super) fn of(language: Language) -> Result<Self, Broken> {
        Catalog::of(language).map(Self)
    }

    /// Says a text that is no failure.
    pub(super) fn note(&self, key: &str, values: &[(&'static str, Value)]) {
        self.say(key, values, |text| tracing::info!(message = text));
    }

    /// Says that it is ready.
    pub(super) fn ready(&self, address: &str) {
        let version = Value::Whole(env!("CARGO_PKG_VERSION").to_owned());
        let address = Value::Written(address.to_owned());
        self.note("serve.ready", &[("version", version), ("address", address)]);
    }

    /// Says that this file of the configuration does not serve, and that the one before goes on.
    pub(super) fn not_renewed(&self, key: &str) {
        let key = Value::Whole(key.to_owned());
        self.alarm("serve.reload.failed", &[("key", key)]);
    }

    /// Says that the system lets nobody else in.
    pub(super) fn crowded(&self) {
        self.alarm("serve.crowded", &[]);
    }

    /// Says that the storage may be of somebody else, and that it has to be started again.
    pub(super) fn lost_lock(&self) {
        self.alarm("serve.lost-lock", &[]);
    }

    /// Says that there are files only for these places.
    pub(super) fn few_files(&self, places: usize) {
        let [count, most] = [places, MOST_CONNECTIONS].map(|one| Value::Whole(one.to_string()));
        let values = [("count", count), ("most", most)];
        self.say("serve.few-files", &values, |text| {
            tracing::warn!(message = text)
        });
    }

    /// The text that says how many lines of the log were lost. It is not said here: whoever writes the log has its own place for
    /// it.
    pub(super) fn lost_lines(&self, count: usize) -> String {
        let count = Value::Whole(count.to_string());
        let text = self.0.fill("serve.lost-lines", &[("count", count)]);
        text.unwrap_or_else(|reason| reason.to_string())
    }

    /// Says a text that is a failure without a code.
    fn alarm(&self, key: &str, values: &[(&'static str, Value)]) {
        self.say(key, values, |text| tracing::error!(message = text));
    }

    /// Says each error in its line, with its code.
    pub(super) fn faults(&self, faults: &Faults) {
        for fault in faults.first() {
            match fault.said(&self.0) {
                Ok((message, what_to_do)) => {
                    let text = format!("{message} {what_to_do}");
                    tracing::error!(code = fault.code().word(), message = text.as_str());
                }
                Err(reason) => tell_broken(&reason),
            }
        }
        match faults.count().saturating_sub(faults.first().len()) {
            0 => {}
            more => self.note("notes.more", &[("count", Value::Whole(more.to_string()))]),
        }
    }

    /// Says what stays closed in a storage that is open.
    pub(super) fn closed(&self, closed: &[StoreFailure], storage: &Path) {
        let mut faults = Faults::default();
        for failure in closed {
            faults.push(of_closed(failure, storage));
        }
        self.faults(&faults);
    }

    fn say(&self, key: &str, values: &[(&'static str, Value)], say: impl Fn(&str)) {
        match self.0.fill(key, values) {
            Ok(text) => say(&text),
            Err(reason) => tell_broken(&reason),
        }
    }
}

/// What is said of something that stays closed in a storage that is open.
pub(super) fn of_closed(closed: &StoreFailure, storage: &Path) -> Fault {
    match closed {
        // No restore was cut, or it would not be open.
        StoreFailure::Damaged(path) if path.as_str() == REPLACED => in_the_way(path),
        StoreFailure::Damaged(path) => damaged("item", path),
        StoreFailure::Refused(path) => unavailable("access", Path::new(path.as_str())),
        StoreFailure::Unavailable | StoreFailure::TooLarge => unavailable("access", storage),
    }
}

/// Says that the program has a mistake: only what is broken, because there may be no text to say it with.
pub(super) fn tell_broken(reason: &Broken) {
    let reason = reason.to_string();
    tracing::error!(code = Code::ApiInternal.word(), message = reason.as_str());
}
