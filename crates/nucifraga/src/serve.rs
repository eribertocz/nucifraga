//! `nucifraga serve`: how the service begins, goes on and ends. It takes the lock of the storage, then listens, and then opens
//! the storage: until it is open it is alive and not ready. It listens to who stops it from before
//! its first step.

mod crowd;
mod kept;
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

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use nucifraga_api::{Door, MOST_CONNECTIONS, Phase, serve as serve_door};
use nucifraga_contracts::{Code, Identifier};
use nucifraga_store::{Directory, OpenFailure, Opened, SystemRandomness, Taken, random_name};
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
use kept::{Reminder, Size};
use queue::Queue;
use readiness::StorageTrials;
use renewal::Renewal;
use signals::{Asks, Reload, Stop};
use voice::{Voice, of_closed, tell_broken};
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
    // Before anything else: who asks to stop is heard from the first moment.
    let signals = signals::listen();
    let (replica, log) = begin_log(system)?;
    let signals = signals.map_err(|_| Broken::System);
    let ended = signals.and_then(|signals| work(configuration, system, replica, signals));
    let exit = ended.unwrap_or_else(|reason| {
        tell_broken(&reason);
        1
    });
    log.finish(LONGEST_LOG);
    Ok(exit)
}

fn work(
    configuration: &Path,
    system: Language,
    replica: Identifier,
    signals: (Stop, Reload),
) -> Result<u8, Broken> {
    let runtime = Builder::new_multi_thread().enable_all().build();
    let runtime = runtime.map_err(|_| Broken::System)?;
    let ended = runtime.block_on(run(configuration, system, replica, signals));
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
    // A new name each time that it starts.
    let replica = random_name(&SystemRandomness).map_err(|_| Broken::System)?;
    let replica = Identifier::ours(&replica).map_err(|_| Broken::System)?;
    let clock = SystemClock::new().ok_or(Broken::System)?;
    let [voice, counts] = [Voice::of(system)?, Voice::of(system)?];
    let log = log::begin(Box::new(clock), &replica, move |lost| {
        counts.lost_lines(lost)
    })?;
    // What the library says of a failure may hold what it was doing (ENG-1.13).
    std::panic::set_hook(Box::new(move |_| voice.faults(&Fault::inside().into())));
    Ok((replica, log))
}

async fn run(
    file: &Path,
    system: Language,
    replica: Identifier,
    (mut stop, mut reload): (impl Asks, impl Asks),
) -> Result<u8, Broken> {
    let (file, examining) = (file.to_owned(), file.to_owned());
    let examining = spawn_blocking(move || examine(&examining));
    let Some(examined) = until(&mut stop, examining).await else {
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
    Ok(
        match service.run(file, examined, &mut stop, &mut reload).await {
            Ok(()) => {
                voice.note("serve.stopped", &[]);
                0
            }
            Err(faults) => {
                voice.faults(&faults);
                faults.exit()
            }
        },
    )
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
    /// What ends what an earlier process left half done in the streams, once the storage is open.
    tidying: Option<JoinHandle<()>>,
}

impl Service {
    /// # Errors
    ///
    /// Why it could not start, or go on. What had begun is ended.
    async fn run(
        self,
        configuration: PathBuf,
        examined: Examined,
        stop: &mut impl Asks,
        reload: &mut impl Asks,
    ) -> Result<(), Faults> {
        let storage = examined.storage()?;
        let listening = examined.listening()?;
        let (path, address) = (storage.path.clone(), listening.address.clone());
        let preparing = prepare(listening, storage, self.replica.clone());
        let Some(prepared) = until(stop, preparing).await else {
            return Ok(());
        };
        let prepared = prepared?;
        if prepared.places < MOST_CONNECTIONS {
            self.voice.few_files(prepared.places);
        }
        let voice = Arc::clone(&self.voice);
        let trials = Arc::new(StorageTrials::new(Arc::clone(&voice), &path, &address));
        let is_new = prepared.storage.is_new();
        let (mut running, renewal) = self.start(prepared, trials);
        let reminder = Reminder {
            configuration,
            storage: path.clone(),
        };
        let serving = async {
            let kept = running.open(&voice, &path).await?;
            if is_new {
                voice.note("serve.first", &[]);
            }
            voice.ready(&address);
            tokio::select! {
                never = renewal::renew(renewal, reload, &voice) => match never {},
                never = reminder.remind(kept, &voice) => match never {},
                // It ends only when it is asked to.
                _ = &mut running.door => Err(Faults::from(Fault::inside())),
            }
        };
        let ended = until(stop, serving).await.unwrap_or(Ok(()));
        running.end().await;
        ended
    }

    /// Lets others in, and begins to open the storage.
    fn start(self, prepared: Prepared, trials: Arc<StorageTrials>) -> (Running, Option<Renewal>) {
        let Prepared {
            renewal,
            storage,
            places,
            listener,
        } = prepared;
        let crowd = Crowd::new(self.voice);
        let door = Door {
            certificate: renewal.as_ref().map(Renewal::certificate),
            places,
            readiness: Arc::clone(&trials) as Arc<_>,
            texts: Arc::new(self.wording),
            crowded: Box::new(move || crowd.refused()),
            randomness: Box::new(SystemRandomness),
        };
        let (end, ending) = watch::channel(Phase::Serving);
        let running = Running {
            trials,
            end,
            door: tokio::spawn(serve_door(listener, door, ending)),
            opening: spawn_blocking(move || storage.open()),
            tidying: None,
        };
        (running, renewal)
    }
}

impl Running {
    /// Waits until the storage is open. From then on it is ready while the storage can be written. It gives how much is still kept
    /// from before a restore.
    ///
    /// # Errors
    ///
    /// It does not open.
    async fn open(&mut self, voice: &Arc<Voice>, path: &Path) -> Result<Size, Fault> {
        let opened = (&mut self.opening).await.map_err(|_| Fault::inside())?;
        let opened = opened.map_err(|failure| storage::not_open(path, failure))?;
        voice.closed(&opened.closed, path);
        let directory = Arc::new(opened.directory);
        let tried = Arc::clone(&directory);
        self.trials.open(Arc::new(move || tried.try_writing()));
        self.tidying = Some(self.tidy(Arc::clone(&directory), Arc::clone(voice), path));
        Ok(Arc::new(move || directory.kept()))
    }

    /// Beside whoever is served, until it ends or the service does (STO-4.13).
    fn tidy(&self, directory: Arc<Directory>, voice: Arc<Voice>, path: &Path) -> JoinHandle<()> {
        let (ending, path) = (self.end.subscribe(), path.to_owned());
        spawn_blocking(move || {
            let is_ending = || *ending.borrow() == Phase::Ending;
            end_half_done(&directory, &is_ending, &voice, &path);
        })
    }

    /// Nobody is told that it is ready from here on. The requests that are open are answered, and the storage is let go.
    async fn end(mut self) {
        self.trials.close();
        self.end.send_replace(Phase::Ending);
        rest_of(&mut self.door).await;
        let of_storage = async {
            rest_of(&mut self.opening).await;
            if let Some(tidying) = &mut self.tidying {
                rest_of(tidying).await;
            }
        };
        timeout(LONGEST_OPENING, of_storage)
            .await
            .unwrap_or_default();
    }
}

/// Ends what was left half done, and then says what stays closed, all together: so the first ones are said, and how many more
/// there are.
fn end_half_done(directory: &Directory, is_ending: &dyn Fn() -> bool, voice: &Voice, path: &Path) {
    let mut faults = Faults::default();
    directory.end_half_done(is_ending, &mut |failure| {
        faults.push(of_closed(&failure, path));
    });
    voice.faults(&faults);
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
    let (renewal, storage) = taking.await.map_err(|_| Fault::inside())??;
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
async fn until<T>(stop: &mut impl Asks, work: impl Future<Output = T>) -> Option<T> {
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
