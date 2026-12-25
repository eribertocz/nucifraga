//! When it says that it is ready (the plan, and OPS-1.2). The clock is that of the test.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::sync_channel;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use nucifraga_api::Readiness;
use nucifraga_store::CannotWrite;
use tokio::time::{Instant, advance};

use super::heard::Heard;
use crate::serve::readiness::StorageTrials;
use crate::serve::voice::Voice;
use crate::texts::Language;

const THREE: Duration = Duration::from_secs(3);
const FIVE: Duration = Duration::from_secs(5);

/// What the disk answers, and how many times it was asked.
#[derive(Clone)]
struct Disk {
    answer: Arc<Mutex<Result<(), CannotWrite>>>,
    asked: Arc<AtomicUsize>,
}

fn trials() -> StorageTrials {
    let voice = Arc::new(Voice::of(Language::English).unwrap());
    StorageTrials::new(voice, Path::new("/data"), "https://a.b")
}

/// Trials of a disk that works.
fn open() -> (StorageTrials, Disk) {
    let disk = Disk {
        answer: Arc::new(Mutex::new(Ok(()))),
        asked: Arc::default(),
    };
    let trials = trials();
    let asked = disk.clone();
    trials.open(Arc::new(move || {
        asked.asked.fetch_add(1, Ordering::Relaxed);
        *asked.answer.lock().unwrap()
    }));
    (trials, disk)
}

async fn is_ready(trials: &StorageTrials) -> bool {
    Readiness::is_ready(trials).await
}

#[tokio::test(start_paused = true)]
async fn ops_1_2_it_is_ready_only_while_the_storage_is_open() {
    let heard = Heard::begin();
    assert!(!is_ready(&trials()).await);
    let (trials, _) = open();
    assert!(is_ready(&trials).await);
    trials.close();
    assert!(!is_ready(&trials).await);
    // That it is not open yet, or not any more, is no failure.
    assert_eq!(heard.lines(), [""; 0]);
}

#[tokio::test(start_paused = true)]
async fn ops_1_2_the_storage_is_tried_once_in_five_seconds_whoever_asks() {
    let (trials, disk) = open();
    for _ in 0..100 {
        assert!(is_ready(&trials).await);
    }
    *disk.answer.lock().unwrap() = Err(CannotWrite::Refused);
    advance(Duration::from_millis(4_999)).await;
    assert!(is_ready(&trials).await);
    assert_eq!(disk.asked.load(Ordering::Relaxed), 1);
    advance(Duration::from_millis(1)).await;
    assert!(!is_ready(&trials).await);
    assert_eq!(disk.asked.load(Ordering::Relaxed), 2);
}

#[tokio::test(start_paused = true)]
async fn ops_1_2_a_change_is_told_once_and_the_last_line_says_how_it_is() {
    let heard = Heard::begin();
    let (trials, disk) = open();
    let mut said = Vec::new();
    for (answer, ready) in [
        (Ok(()), true),
        (Err(CannotWrite::Full), false),
        (Err(CannotWrite::Full), false),
        (Ok(()), true),
        (Err(CannotWrite::Refused), false),
        (Ok(()), true),
        (Ok(()), true),
    ] {
        *disk.answer.lock().unwrap() = answer;
        advance(FIVE).await;
        assert_eq!(is_ready(&trials).await, ready);
        said.push(heard.lines());
    }
    let counts: Vec<usize> = said.iter().map(Vec::len).collect();
    assert_eq!(counts, [0, 1, 0, 1, 1, 1, 0]);
    let full = "There is no space left on the disk of /data.";
    assert!(said[1][0].contains(full) && said[1][0].contains("\"NUC_STO_UNAVAILABLE\""));
    assert!(said[3][0].contains("is ready at https://a.b."));
    assert!(said[4][0].contains("The folder /data cannot be read or written."));
}

/// A disk that hangs has one thread and no more, and nobody who asks waits for it.
#[tokio::test(start_paused = true)]
async fn ops_1_2_a_disk_that_does_not_answer_is_not_ready_and_is_asked_once() {
    let trials = trials();
    let (release, released) = sync_channel::<()>(1);
    let released = Mutex::new(released);
    let asked = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&asked);
    trials.open(Arc::new(move || {
        count.fetch_add(1, Ordering::Relaxed);
        released
            .lock()
            .unwrap()
            .recv()
            .map_err(|_| CannotWrite::Refused)
    }));
    let since = Instant::now();
    for passed in [3, 6, 9] {
        // The clock does not go on by itself while a thread works.
        let (ready, ()) = tokio::join!(is_ready(&trials), advance(THREE));
        assert!(!ready);
        assert_eq!(since.elapsed().as_secs(), passed);
    }
    // It ends well, but late: it has failed, also for whoever asks now.
    release.send(()).unwrap();
    assert!(!is_ready(&trials).await);
    assert_eq!(asked.load(Ordering::Relaxed), 1);
    // The next one answers at once.
    release.send(()).unwrap();
    advance(FIVE).await;
    assert!(is_ready(&trials).await);
    assert_eq!(asked.load(Ordering::Relaxed), 2);
}

#[tokio::test(start_paused = true)]
async fn ops_1_2_a_storage_that_is_closed_during_a_trial_is_not_ready() {
    let trials = Arc::new(trials());
    let (begun, begins) = sync_channel::<()>(1);
    let (release, released) = sync_channel::<()>(1);
    let released = Mutex::new(released);
    trials.open(Arc::new(move || {
        begun.send(()).unwrap();
        released
            .lock()
            .unwrap()
            .recv()
            .map_err(|_| CannotWrite::Refused)
    }));
    let asks = Arc::clone(&trials);
    let ready = tokio::spawn(async move { is_ready(&asks).await });
    let began = tokio::task::spawn_blocking(move || begins.recv().unwrap());
    began.await.unwrap();
    trials.close();
    release.send(()).unwrap();
    assert!(!ready.await.unwrap());
}

#[tokio::test(start_paused = true)]
async fn ops_1_2_a_trial_that_fails_inside_is_not_ready() {
    let (trials, _) = open();
    // As a failure of the program does, without writing the number of its thread.
    trials.open(Arc::new(|| std::panic::resume_unwind(Box::new(()))));
    assert!(!is_ready(&trials).await);
}

/// It is told once, also when the disk already failed, and nothing that comes later hides it.
#[tokio::test(start_paused = true)]
async fn sto_1_9_that_the_lock_was_lost_is_told_once() {
    let heard = Heard::begin();
    let (trials, disk) = open();
    let mut said = Vec::new();
    for answer in [
        CannotWrite::Refused,
        CannotWrite::LockLost,
        CannotWrite::Refused,
        CannotWrite::LockLost,
    ] {
        *disk.answer.lock().unwrap() = Err(answer);
        advance(FIVE).await;
        assert!(!is_ready(&trials).await);
        said.extend(heard.lines());
    }
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said[0].contains("cannot be read or written"));
    assert!(said[1].contains("start Nucifraga again.") && !said[1].contains("code"));
}
