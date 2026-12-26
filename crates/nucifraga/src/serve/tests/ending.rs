//! The stop when something hangs or has not begun, and what fails inside (OPS-1.2, ENG-1.13).

use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::sync_channel;
use std::time::Duration;

use nucifraga_api::Phase;
use nucifraga_contracts::Identifier;
use nucifraga_store::{OpenFailure, Opened};
use tokio::runtime::Runtime;
use tokio::sync::watch;
use tokio::task::{JoinHandle, spawn_blocking};
use tokio::time::{Instant, advance};

use super::heard::Heard;
use crate::configuration::examine;
use crate::serve::readiness::StorageTrials;
use crate::serve::signals::Asks;
use crate::serve::voice::Voice;
use crate::serve::wording::Wording;
use crate::serve::{Running, Service, begin_log, end_half_done};
use crate::tests::folder::{Folder, with};
use crate::texts::Language;

/// Somebody has already asked, or nobody ever will.
struct Asked(bool);

impl Asks for Asked {
    async fn wait(&mut self) {
        if !self.0 {
            std::future::pending().await
        }
    }
}

fn voice() -> Arc<Voice> {
    Arc::new(Voice::of(Language::English).unwrap())
}

#[tokio::test(start_paused = true)]
async fn ops_1_2_an_opening_that_hangs_has_five_seconds_to_end() {
    let (release, released) = sync_channel::<()>(1);
    let has_ended = Arc::new(AtomicBool::new(false));
    let ends = Arc::clone(&has_ended);
    let running = running(spawn_blocking(move || {
        // Whoever waits for it sees that it ended, and does not hang.
        released
            .recv_timeout(Duration::from_secs(20))
            .unwrap_or_default();
        ends.store(true, Ordering::Relaxed);
        Err(OpenFailure::Unavailable)
    }));
    let since = Instant::now();
    // While a thread works, the clock goes on only if somebody moves it.
    let moves = async {
        while !has_ended.load(Ordering::Relaxed) {
            advance(Duration::from_millis(100)).await;
        }
    };
    tokio::select! {
        () = running.end() => {}
        () = moves => {}
    }
    assert!(!has_ended.load(Ordering::Relaxed));
    let waited = since.elapsed().as_millis();
    assert!((5_000..6_000).contains(&waited), "{waited}");
    drop(release);
}

fn running(opening: JoinHandle<Result<Opened, OpenFailure>>) -> Running {
    let trials = StorageTrials::new(voice(), Path::new("/data"), "https://a.b");
    Running {
        trials: Arc::new(trials),
        end: watch::Sender::new(Phase::Serving),
        door: tokio::spawn(async {}),
        opening,
        tidying: None,
    }
}

/// It would take as long as what is left to end.
#[tokio::test]
async fn sto_4_13_what_was_left_half_done_does_not_hold_the_stop() {
    let folder = Folder::new();
    let file = folder.configured(&with("server", "listen_port = 1"));
    let open = || {
        let replica = Identifier::ours("r1").unwrap();
        let storage = examine(&file).storage().unwrap();
        crate::storage::take(storage, replica).unwrap().open()
    };
    drop(open().unwrap());
    let left = folder.path("data/streams/mission/m1/.tmp-00");
    std::fs::create_dir_all(left.parent().unwrap()).unwrap();
    std::fs::write(&left, "half").unwrap();
    let directory = Arc::new(open().unwrap().directory);
    let running = running(spawn_blocking(|| Err(OpenFailure::Unavailable)));
    let tidy = || running.tidy(Arc::clone(&directory), voice(), &folder.path("data"));
    running.end.send_replace(Phase::Ending);
    tidy().await.unwrap();
    assert!(left.exists());
    running.end.send_replace(Phase::Serving);
    tidy().await.unwrap();
    assert!(!left.exists());
}

/// With permissions changed by mistake, there may be a million.
#[test]
fn sto_4_13_what_stays_closed_in_the_streams_has_a_limit_and_its_count() {
    let folder = Folder::new();
    let file = folder.configured(&with("server", "listen_port = 1"));
    let replica = Identifier::ours("r1").unwrap();
    let storage = crate::storage::take(examine(&file).storage().unwrap(), replica);
    let directory = storage.unwrap().open().unwrap().directory;
    for number in 0..1_003 {
        let strange = format!("data/streams/mission/m{number}/.tmp-00/x");
        std::fs::create_dir_all(folder.path(&strange)).unwrap();
    }
    let heard = Heard::begin();
    end_half_done(&directory, &|| false, &voice(), &folder.path("data"));
    let lines = heard.lines();
    assert_eq!(lines.len(), 1_001);
    assert!(
        lines[0].contains("streams/mission/m0/.tmp-00"),
        "{}",
        lines[0]
    );
    assert!(lines[1_000].contains("There are 3 more like these."));
}

/// So that nobody uses the storage once the service has ended.
#[tokio::test]
async fn sto_4_13_the_end_waits_for_what_is_being_ended_in_a_stream() {
    let mut running = running(spawn_blocking(|| Err(OpenFailure::Unavailable)));
    let has_ended = Arc::new(AtomicBool::new(false));
    let ends = Arc::clone(&has_ended);
    running.tidying = Some(spawn_blocking(move || {
        std::thread::sleep(Duration::from_millis(100));
        ends.store(true, Ordering::Relaxed);
    }));
    running.end().await;
    assert!(has_ended.load(Ordering::Relaxed));
}

/// Somebody has already asked when it begins: it does not go on to open the storage.
#[test]
fn ops_1_2_a_stop_while_it_prepares_is_heard() {
    let folder = Folder::new();
    let file = folder.configured(&with("server", "listen_port = 1"));
    let service = Service {
        voice: voice(),
        wording: Wording::new(None, Language::English).unwrap(),
        replica: Identifier::ours("r1").unwrap(),
    };
    let runtime = Runtime::new().unwrap();
    let ended = runtime.block_on(service.run(
        file.clone(),
        examine(&file),
        &mut Asked(true),
        &mut Asked(false),
    ));
    // It waits for what was left behind.
    drop(runtime);
    assert_eq!(ended, Ok(()));
    assert!(!folder.path("data").join("format").exists());
}

/// What comes before the service has threads is not told to nobody.
#[cfg(unix)]
#[test]
fn ops_1_2_a_signal_that_comes_before_the_service_runs_is_heard() {
    let (mut stop, _reload) = crate::serve::signals::listen().unwrap();
    let mut kill = Command::new("kill");
    kill.args(["-s", "TERM", &std::process::id().to_string()]);
    assert!(kill.status().unwrap().success());
    let runtime = Runtime::new().unwrap();
    let heard = runtime
        .block_on(async { tokio::time::timeout(Duration::from_secs(60), stop.wait()).await });
    assert!(heard.is_ok());
}

/// With it, this test is the process where something fails.
const FAILS: &str = "NUCIFRAGA_TEST_FAILS";
const SECRET: &str = "invented-for-a-test";

#[test]
fn eng_1_13_what_fails_inside_is_told_without_what_it_was_doing() {
    if std::env::var_os(FAILS).is_some() {
        let (_, log) = begin_log(Language::English).unwrap();
        let fails = std::thread::spawn(|| panic!("{SECRET}"));
        assert!(fails.join().is_err());
        log.finish(Duration::from_secs(60));
        return;
    }
    let name = "serve::tests::ending::eng_1_13_what_fails_inside_is_told_without_what_it_was_doing";
    let ended = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env(FAILS, "")
        .output()
        .unwrap();
    assert!(ended.status.success());
    let said = [ended.stdout, ended.stderr].map(|said| String::from_utf8(said).unwrap());
    let said = said.concat();
    assert!(said.contains("{\"code\":\"NUC_API_INTERNAL\""), "{said}");
    assert!(!said.contains(SECRET), "{said}");
}
