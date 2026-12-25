//! `nucifraga probe`: whether the service that runs with a configuration is ready (OPS-1.2).

use std::path::Path;

use nucifraga_api::{Asked, Encryption, ask};
use nucifraga_contracts::Code;

use crate::answer::{Answer, Fault, Faults, Note};
use crate::commands::PROBE;
use crate::configuration::{ADDRESS, Listening, examine};
use crate::texts::{Language, Value};

/// What it says, and the language of the configuration.
pub fn probe(configuration: &Path) -> (Answer, Option<Language>) {
    let examined = examine(configuration);
    let language = examined.language;
    let (faults, notes) = match examined.listening().and_then(|one| answers(&one)) {
        Ok(()) => (Faults::default(), vec![Note::new("probe.ok", Vec::new())]),
        Err(faults) => (faults, Vec::new()),
    };
    (Answer::new(PROBE, faults, notes), language)
}

fn answers(listening: &Listening) -> Result<(), Faults> {
    let encryption = match listening.files {
        Some(_) => Encryption::Tls,
        None => Encryption::None,
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| Fault::new(Code::ApiInternal, "in-a-command", "", Vec::new()))?;
    let case = match runtime.block_on(ask(listening.near(), listening.name(), encryption)) {
        Asked::Ready => return Ok(()),
        Asked::NotReady => "not-ready",
        Asked::Nothing => "",
    };
    let address = Value::Written(listening.address.clone());
    let values = vec![("address", address)];
    Err(Fault::new(Code::DelNotAnswering, case, ADDRESS, values).into())
}
