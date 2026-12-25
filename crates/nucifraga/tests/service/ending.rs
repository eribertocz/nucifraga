//! How it ends, at any moment (OPS-1.2, and "Besides (C6)" of the plan).

use std::io::Write;
use std::time::{Duration, Instant};

use super::process::{Answer, Folder, wait_until};

/// What C6 gives it.
const LONGEST: Duration = Duration::from_secs(30);

#[test]
fn ops_1_2_it_stops_with_0_and_answers_the_request_that_was_open() {
    let folder = Folder::new();
    let mut service = folder.start();
    let mut open = service.connect().unwrap();
    let request =
        "POST /a HTTP/1.1\r\nHost: a\r\nContent-Length: 2\r\nExpect: 100-continue\r\n\r\n";
    open.write_all(request.as_bytes()).unwrap();
    // It has begun to receive it: it says that it waits for the body.
    let mut waits = [0; 25];
    std::io::Read::read_exact(&mut open, &mut waits).unwrap();
    assert_eq!(&waits, b"HTTP/1.1 100 Continue\r\n\r\n");
    let since = Instant::now();
    service.stop();
    // Nobody else is let in, and this one is still answered.
    wait_until("it lets nobody in", || service.connect().is_err());
    open.write_all(b"ab").unwrap();
    // It reads until the connection is closed. The answer may not say that it will be: who lets others in and who answers do not
    // know of the stop at the same instant.
    let answer = Answer::read(open, service.folder);
    assert_eq!(answer.state, "404");
    assert_eq!(answer.error().code.as_str(), "NUC_API_ROUTE");
    let (exit, lines) = service.end();
    assert_eq!(exit, Some(0));
    assert!(since.elapsed() < LONGEST);
    let messages: Vec<&str> = lines.iter().map(|line| line.message()).collect();
    assert_eq!(messages, ["Nucifraga stopped in order."]);
    drop(service);
    // It let go of everything.
    folder.start().stop_in_order();
}

/// It is asked as soon as each thing of its first start is there. Before it listens to who stops it, the system ends it.
#[cfg(unix)]
#[test]
fn ops_1_2_it_stops_at_any_moment_of_its_start_and_the_next_one_goes_on() {
    let folder = Folder::new();
    for moment in [
        "",
        "data",
        "data/lock",
        "data/installation",
        "data/keys/_/names",
        "data/format",
        "data/reserve",
        "data/reserve/space",
        "data/reserve/1",
        "data/reserve/1000",
    ] {
        if folder.data().exists() {
            std::fs::remove_dir_all(folder.data()).unwrap();
        }
        let mut service = folder.begin();
        wait_until(moment, || {
            let ended = service.process.try_wait().unwrap();
            assert!(ended.is_none(), "{moment}");
            folder.path.join(moment).exists()
        });
        service.stop();
        let (exit, lines) = service.end();
        if moment.is_empty() && exit.is_none() {
            assert!(lines.is_empty(), "{lines:?}");
        } else {
            assert_eq!(exit, Some(0), "{moment}: {lines:?}");
            let last = lines.last().unwrap().message();
            assert_eq!(last, "Nucifraga stopped in order.", "{moment}");
        }
        drop(service);
        folder.start().stop_in_order();
    }
}

/// `Ctrl+C`.
#[cfg(unix)]
#[test]
fn ops_1_2_it_also_stops_from_a_keyboard() {
    let folder = Folder::new();
    let mut service = folder.start();
    super::process::signal(&service.process, "INT");
    assert_eq!(service.end().0, Some(0));
}

/// Without a certificate there is nothing to read again, and the signal does not end it.
#[cfg(unix)]
#[test]
fn cfg_1_2_a_signal_to_read_again_does_not_end_it() {
    let folder = Folder::new();
    let service = folder.start();
    for _ in 0..3 {
        super::process::signal(&service.process, "HUP");
    }
    assert_eq!(service.ask("GET /readyz HTTP/1.1").state, "200");
    service.stop_in_order();
}

/// Windows does not let the folder go while its lock is open.
#[cfg(unix)]
#[test]
fn ops_2_3_a_storage_that_goes_away_is_told_with_the_request_that_found_it() {
    let folder = Folder::new();
    let mut service = folder.start();
    let (data, elsewhere) = (service.folder.data(), service.folder.path.join("elsewhere"));
    std::fs::rename(&data, &elsewhere).unwrap();
    let trace = "4bf92f3577b34da6a3ce929d0e0e4736";
    let answer = service.ask(&format!(
        "GET /readyz HTTP/1.1\r\ntraceparent: 00-{trace}-00f067aa0ba902b7-01"
    ));
    assert_eq!(answer.state, "503");
    let line = service.line().unwrap();
    assert!(
        line.message()
            .starts_with("The folder of the storage was changed or moved")
    );
    assert_eq!((line.get("level"), line.code()), (Some("error"), None));
    assert_eq!(line.get("request_id"), answer.head("x-request-id"));
    assert_eq!(line.get("trace_id"), Some(trace));
    let probe = service.folder.probe();
    assert_eq!(probe.status.code(), Some(1));
    let said = String::from_utf8(probe.stdout).unwrap();
    assert!(said.contains("is started at http://localhost:1, but it is not ready."));
    std::fs::rename(&elsewhere, &data).unwrap();
    service.stop_in_order();
}
