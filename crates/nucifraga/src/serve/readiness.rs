//! Whether the service can do its work: the storage is open and can be written now.

use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use nucifraga_api::Readiness;
use nucifraga_store::CannotWrite;
use tokio::task::{JoinHandle, spawn_blocking};
use tokio::time::{Instant, timeout};

use super::voice::Voice;
use crate::storage::unavailable;

/// The storage is tried at most once in this time, whoever asks and however many they are.
const BETWEEN_TRIALS: Duration = Duration::from_secs(5);

/// What whoever asks waits for a trial. It leaves time for the answer, which `probe` expects in 4 seconds.
const LONGEST_TRIAL: Duration = Duration::from_secs(3);

/// Writes in the storage, and says whether it could. It may take any time.
type Trial = Arc<dyn Fn() -> Result<(), CannotWrite> + Send + Sync>;

/// Tries the storage when somebody asks, and says in the log when it begins to fail and when it works again.
pub(super) struct StorageTrials {
    /// Nothing, until the storage is open and since it is closed.
    trial: Mutex<Option<Trial>>,
    trials: tokio::sync::Mutex<Trials>,
    /// What was said last in the log.
    said: Mutex<Result<(), CannotWrite>>,
    voice: Arc<Voice>,
    storage: PathBuf,
    address: String,
}

#[derive(Default)]
struct Trials {
    /// The one that has not ended. There is never another at the same time: a disk that does not answer would take a thread for
    /// each one.
    running: Option<JoinHandle<Ended>>,
    last: Option<Ended>,
}

#[derive(Clone, Copy)]
struct Ended {
    at: Instant,
    told: Result<(), CannotWrite>,
}

impl StorageTrials {
    pub(super) fn new(voice: Arc<Voice>, storage: &Path, address: &str) -> Self {
        Self {
            trial: Mutex::default(),
            trials: tokio::sync::Mutex::default(),
            said: Mutex::new(Ok(())),
            voice,
            storage: storage.to_owned(),
            address: address.to_owned(),
        }
    }

    /// The storage is open, and this tries it.
    pub(super) fn open(&self, trial: Trial) {
        *self.trial() = Some(trial);
    }

    /// From now on nobody is told that it is ready, and the storage is let go when its last trial ends.
    pub(super) fn close(&self) {
        *self.trial() = None;
    }

    fn trial(&self) -> MutexGuard<'_, Option<Trial>> {
        self.trial.lock().unwrap_or_else(PoisonError::into_inner)
    }

    async fn is_ready(&self) -> bool {
        let trial = self.trial().clone();
        let Some(trial) = trial else {
            return false;
        };
        let tried = timeout(LONGEST_TRIAL, self.tried(trial)).await;
        let told = tried.unwrap_or(Err(CannotWrite::Refused));
        // It may have been closed meanwhile.
        let is_open = self.trial().is_some();
        if is_open {
            self.tell(told);
        }
        is_open && told.is_ok()
    }

    /// The last trial if it is recent, or a new one. Whoever leaves before its end lets it go on for the next one that asks.
    async fn tried(&self, trial: Trial) -> Result<(), CannotWrite> {
        let mut trials = self.trials.lock().await;
        loop {
            if let Some(running) = &mut trials.running {
                let ended = running.await;
                trials.running = None;
                trials.last = Some(ended.unwrap_or_else(|_| Ended::refused()));
            }
            if let Some(last) = trials.last
                && last.at.elapsed() < BETWEEN_TRIALS
            {
                return last.told;
            }
            let trial = Arc::clone(&trial);
            let since = Instant::now();
            trials.running = Some(spawn_blocking(move || Ended::of(&trial, since)));
        }
    }

    /// Only when it begins to fail, when it works again and when it will not any more, so that the log does not repeat it for
    /// whoever asks each second.
    fn tell(&self, told: Result<(), CannotWrite>) {
        let mut said = self.said.lock().unwrap_or_else(PoisonError::into_inner);
        let is_news = said.is_ok() != told.is_ok() || told == Err(CannotWrite::LockLost);
        if *said == told || !is_news {
            return;
        }
        *said = told;
        let case = match told {
            Ok(()) => return self.voice.ready(&self.address),
            Err(CannotWrite::LockLost) => return self.voice.lost_lock(),
            Err(CannotWrite::Full) => "full",
            Err(CannotWrite::Refused) => "access",
        };
        self.voice.faults(&unavailable(case, &self.storage).into());
    }
}

impl Ended {
    /// Tries what was asked for then, and one that lasts more than whoever asks waits has failed, also for whoever asks
    /// later: a slow disk would be ready and not ready in turns.
    fn of(trial: &Trial, since: Instant) -> Self {
        let told = trial();
        let ended = Self {
            at: Instant::now(),
            told,
        };
        if since.elapsed() < LONGEST_TRIAL {
            ended
        } else {
            Self::refused()
        }
    }

    fn refused() -> Self {
        Self {
            at: Instant::now(),
            told: Err(CannotWrite::Refused),
        }
    }
}

impl Readiness for StorageTrials {
    fn is_ready(&self) -> Pin<Box<dyn Future<Output = bool> + Send + '_>> {
        Box::pin(self.is_ready())
    }
}
