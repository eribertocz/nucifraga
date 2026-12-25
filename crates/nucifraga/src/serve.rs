//! `nucifraga serve`: how the service begins, goes on and ends. It takes the lock of the storage, then listens, and then opens
//! the storage: until it is open it is alive and not ready. It listens to who stops it from before
//! its first step.

mod crowd;
mod log;
mod places;
mod queue;
mod readiness;
mod renewal;
mod signals;
mod voice;
mod wording;

#[cfg(test)]
mod tests;

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use nucifraga_api::{Door, MOST_CONNECTIONS, Phase, serve as serve_door};
use nucifraga_contracts::{Code, Identifier};
use nucifraga_ports::Randomness;
use nucifraga_store::{OpenFailure, Opened, SystemRandomness, Taken};
use tokio::net::TcpListener;
use tokio::runtime::Builder;
use tokio::sync::watch;
use tokio::task::{JoinHandle, spawn_blocking};
use tokio::time::timeout;

use crate::answer::{Answer, Fault, Faults};
use crate::broken::Broken;
use crate::clock::SystemClock;
use crate::configuration::{Examined, LISTEN_PORT, Listening, Storage, examine};
use crate::storage;
use crate::texts::{Language, Value};
use crowd::Crowd;
use queue::Queue;
use readiness::StorageTrials;
use renewal::Renewal;
use signals::{Reload, Stop};
use voice::{Voice, tell_broken};
use wording::Wording;

/// What an opening of the storage that a stop finds half done has to end. If it does not, the next start goes on from there.
const LONGEST_OPENING: Duration = Duration::from_secs(5);

/// What whoever reads the log has, when it ends, to read what is left of it.
const LONGEST_LOG: Duration = Duration::from_secs(2);

/// Serves until somebody stops it, and gives the code of exit. All that it says goes to the log.
///
/// # Errors
///
/// There is no log to say anything.
pub fn serve(configuration: &Path, system: Language) -> Result<u8, Broken> {
    let (replica, log) = begin_log(system)?;
    let ended = work(configuration, system, replica);
    let exit = ended.unwrap_or_else(|reason| {
        tell_broken(&reason);
        1
    });
    log.finish(LONGEST_LOG);
    Ok(exit)
}

fn work(configuration: &Path, system: Language, replica: Identifier) -> Result<u8, Broken> {
    let runtime = Builder::new_multi_thread().enable_all().build();
    let runtime = runtime.map_err(|_| Broken::System)?;
    let ended = runtime.block_on(run(configuration, system, replica));
    // A call to a disk that does not answer would be waited for without an end.
    runtime.shutdown_background();
    ended
}

/// The answer to a `serve` that was badly written, which also goes to the log (OPS-1.3).
///
/// # Errors
///
/// Those of `serve`.
pub fn refuse(answer: &Answer, system: Language) -> Result<u8, Broken> {
    let (_, log) = begin_log(system)?;
    Voice::of(system)?.faults(answer.faults());
    log.finish(LONGEST_LOG);
    Ok(answer.exit())
}

/// From now on what is said goes to the standard output, in the name of this replica, and also that something failed inside.
fn begin_log(system: Language) -> Result<(Identifier, Arc<Queue>), Broken> {
    let replica = replica(&SystemRandomness).ok_or(Broken::System)?;
    let clock = SystemClock::new().ok_or(Broken::System)?;
    let [voice, counts] = [Voice::of(system)?, Voice::of(system)?];
    let log = log::begin(Box::new(clock), &replica, move |lost| {
        counts.lost_lines(lost)
    })?;
    // What the library says of a failure may hold what it was doing (ENG-1.13).
    std::panic::set_hook(Box::new(move |_| voice.faults(&broken().into())));
    Ok((replica, log))
}

/// A new name each time that it starts.
fn replica(randomness: &dyn Randomness) -> Option<Identifier> {
    let mut random = [0; 16];
    randomness.fill(&mut random).ok()?;
    let digits: String = random.iter().map(|byte| format!("{byte:02x}")).collect();
    Identifier::ours(&digits).ok()
}

async fn run(file: &Path, system: Language, replica: Identifier) -> Result<u8, Broken> {
    let (mut stop, reload) = signals::listen().map_err(|_| Broken::System)?;
    let file = file.to_owned();
    let Some(examined) = until(&mut stop, spawn_blocking(move || examine(&file))).await else {
        Voice::of(system)?.note("serve.stopped", &[]);
        return Ok(0);
    };
    let examined = examined.map_err(|_| Broken::System)?;
    let language = examined.language;
    let voice = Arc::new(Voice::of(language.unwrap_or(system))?);
    let service = Service {
        wording: Wording::new(language, system)?,
        voice: Arc::clone(&voice),
        replica,
    };
    Ok(match service.run(examined, &mut stop, reload).await {
        Ok(()) => {
            voice.note("serve.stopped", &[]);
            0
        }
        Err(faults) => {
            voice.faults(&faults);
            faults.exit()
        }
    })
}

/// What is needed from the first moment.
struct Service {
    voice: Arc<Voice>,
    wording: Wording,
    replica: Identifier,
}

/// What it has before letting anybody in.
struct Prepared {
    renewal: Option<Renewal>,
    storage: Taken,
    /// How many connections there are files for.
    places: usize,
    listener: TcpListener,
}

/// What goes on at the same time from when it listens.
struct Running {
    trials: Arc<StorageTrials>,
    end: watch::Sender<Phase>,
    door: JoinHandle<()>,
    opening: JoinHandle<Result<Opened, OpenFailure>>,
}

impl Service {
    /// # Errors
    ///
    /// Why it could not start, or go on. What had begun is ended.
    async fn run(self, examined: Examined, stop: &mut Stop, reload: Reload) -> Result<(), Faults> {
        let storage = examined.storage()?;
        let listening = examined.listening()?;
        let (path, address) = (storage.path.clone(), listening.address.clone());
        let preparing = prepare(listening, storage, self.replica.clone());
        let Some(prepared) = until(stop, preparing).await else {
            return Ok(());
        };
        let Prepared {
            renewal,
            storage,
            places,
            listener,
        } = prepared?;
        if places < MOST_CONNECTIONS {
            self.voice.few_files(places);
        }
        let voice = Arc::clone(&self.voice);
        let trials = Arc::new(StorageTrials::new(Arc::clone(&self.voice), &path, &address));
        let door = self.door(places, renewal.as_ref(), Arc::clone(&trials));
        let (end, ending) = watch::channel(Phase::Serving);
        let is_new = storage.is_new();
        let mut running = Running {
            trials,
            end,
            door: tokio::spawn(serve_door(listener, door, ending)),
            opening: spawn_blocking(move || storage.open()),
        };
        let serving = async {
            running.open(&voice, &path).await?;
            if is_new {
                voice.note("serve.first", &[]);
            }
            voice.ready(&address);
            tokio::select! {
                never = renewal::renew(renewal, reload, &voice) => match never {},
                // It ends only when it is asked to.
                _ = &mut running.door => Err(Faults::from(broken())),
            }
        };
        let ended = until(stop, serving).await.unwrap_or(Ok(()));
        running.end().await;
        ended
    }

    fn door(self, places: usize, renewal: Option<&Renewal>, trials: Arc<StorageTrials>) -> Door {
        let crowd = Crowd::new(self.voice);
        Door {
            certificate: renewal.map(Renewal::certificate),
            places,
            readiness: trials,
            texts: Arc::new(self.wording),
            crowded: Box::new(move || crowd.refused()),
            randomness: Box::new(SystemRandomness),
        }
    }
}

impl Running {
    /// Waits until the storage is open. From then on it is ready while the storage can be written.
    ///
    /// # Errors
    ///
    /// It does not open.
    async fn open(&mut self, voice: &Voice, path: &Path) -> Result<(), Fault> {
        let opened = (&mut self.opening).await.map_err(|_| broken())?;
        let opened = opened.map_err(|failure| storage::not_open(path, failure))?;
        voice.closed(&opened.closed, path);
        let directory = opened.directory;
        self.trials.open(Arc::new(move || directory.try_writing()));
        Ok(())
    }

    /// Nobody is told that it is ready from here on. The requests that are open are answered, and the storage is let go.
    async fn end(mut self) {
        self.trials.close();
        self.end.send_replace(Phase::Ending);
        rest_of(&mut self.door).await;
        let opening = timeout(LONGEST_OPENING, rest_of(&mut self.opening)).await;
        opening.unwrap_or_default();
    }
}

/// Reads the certificate, takes the storage and listens, in this order: a second service on the same storage has to say that,
/// and not that the port is busy (STO-1.9).
async fn prepare(
    listening: Listening,
    storage: Storage,
    replica: Identifier,
) -> Result<Prepared, Faults> {
    let place = listening.place;
    let taking = spawn_blocking(move || {
        let renewal = listening.files.map(Renewal::new).transpose()?;
        Ok::<_, Fault>((renewal, storage::take(storage, replica)?))
    });
    let (renewal, storage) = taking.await.map_err(|_| broken())??;
    let places = places::places(place);
    let listener = TcpListener::bind(place).await.map_err(|_| {
        let [address, port] = [place.ip().to_string(), place.port().to_string()].map(Value::Whole);
        let values = vec![("address", address), ("port", port)];
        Fault::new(Code::DelListen, "", LISTEN_PORT, values)
    })?;
    Ok(Prepared {
        renewal,
        storage,
        places,
        listener,
    })
}

/// Does something until somebody asks to stop. Then there is nothing.
async fn until<T>(stop: &mut Stop, work: impl Future<Output = T>) -> Option<T> {
    tokio::select! {
        () = stop.wait() => None,
        done = work => Some(done),
    }
}

/// Waits for what is left of a task. One that has already told how it ended is not to be asked again.
async fn rest_of<T>(task: &mut JoinHandle<T>) {
    if !task.is_finished() {
        task.await.map(drop).unwrap_or_default();
    }
}

/// Something failed that never should.
fn broken() -> Fault {
    Fault::new(Code::ApiInternal, "in-a-command", "", Vec::new())
}
