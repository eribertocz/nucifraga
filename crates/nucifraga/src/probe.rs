//! `nucifraga probe`: whether the service that runs with a configuration is ready (OPS-1.2).

use std::path::Path;
use std::sync::mpsc::sync_channel;
use std::thread::Builder;
use std::time::{Duration, Instant};

use nucifraga_api::{Asked, Encryption, ask};
use nucifraga_contracts::Code;

use crate::answer::{Answer, Fault, Faults, Note};
use crate::commands::PROBE;
use crate::configuration::{ADDRESS, Found, Listening, find_service, unreadable};
use crate::texts::{Language, Value};

/// For all that it does, reading its configuration included. It leaves time, of its 5 seconds, to begin and to end the program.
pub(crate) const LONGEST: Duration = Duration::from_secs(4);

/// What it says, and the language of the configuration.
pub fn probe(configuration: &Path) -> (Answer, Option<Language>) {
    probe_in(LONGEST, configuration, find_service)
}

/// The same in another time, and with who reads the file.
pub(crate) fn probe_in(
    longest: Duration,
    configuration: &Path,
    find: fn(&Path) -> Found,
) -> (Answer, Option<Language>) {
    let since = Instant::now();
    let file = configuration.to_owned();
    let found = within(longest, move || find(&file));
    // A disk that does not answer has not given it.
    let (listening, language) =
        found.unwrap_or_else(|| (Err(unreadable(configuration).into()), None));
    let left = longest.saturating_sub(since.elapsed());
    let (faults, notes) = match listening.and_then(|one| answers(&one, left)) {
        Ok(()) => (Faults::default(), vec![Note::new("probe.ok", Vec::new())]),
        Err(faults) => (faults, Vec::new()),
    };
    (Answer::new(PROBE, faults, notes), language)
}

/// Does something in a thread of its own, and gives nothing if it takes longer. The thread ends with the process.
fn within<T: Send + 'static>(
    longest: Duration,
    work: impl FnOnce() -> T + Send + 'static,
) -> Option<T> {
    let (done, waits) = sync_channel(1);
    // If nobody waits any more, what it did is of nobody.
    let thread = Builder::new().spawn(move || done.send(work()).unwrap_or_default());
    thread.ok().and_then(|_| waits.recv_timeout(longest).ok())
}

fn answers(listening: &Listening, longest: Duration) -> Result<(), Faults> {
    let encryption = match listening.files {
        Some(_) => Encryption::Tls,
        None => Encryption::None,
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| Fault::inside())?;
    let asked = ask(listening.near(), listening.name(), encryption, longest);
    let case = match runtime.block_on(asked) {
        Asked::Ready => return Ok(()),
        Asked::NotReady => "not-ready",
        Asked::Nothing => "",
    };
    let address = Value::Written(listening.address.clone());
    let values = vec![("address", address)];
    Err(Fault::new(Code::DelNotAnswering, case, ADDRESS, values).into())
}
