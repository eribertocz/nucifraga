//! What the system sees that it does (THR-4.8).

use std::collections::BTreeMap;
use std::io::{ErrorKind, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant, SystemTime};

use super::process::{Answer, Folder, PROGRAM, Service, exit, wait_until};

/// Everything inside a folder but the storage, with when it was last written.
fn outside(folder: &Folder) -> BTreeMap<PathBuf, SystemTime> {
    let mut found = BTreeMap::new();
    let mut waiting = vec![folder.path.clone()];
    while let Some(path) = waiting.pop() {
        if path == folder.data() {
            continue;
        }
        let about = path.metadata().unwrap();
        // That the storage was made is seen in the folder above.
        if path != folder.path {
            found.insert(path.clone(), about.modified().unwrap());
        }
        if about.is_dir() {
            let entries = std::fs::read_dir(&path).unwrap();
            waiting.extend(entries.map(|entry| entry.unwrap().path()));
        }
    }
    found
}

/// The files that it has open and can write in.
fn open(service: &Service) -> Vec<PathBuf> {
    let process = PathBuf::from(format!("/proc/{}", service.process.id()));
    let mut files = Vec::new();
    for entry in std::fs::read_dir(process.join("fd")).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().into_string().unwrap();
        let about = std::fs::read_to_string(process.join("fdinfo").join(&name)).unwrap_or_default();
        let flags = about.lines().find_map(|line| line.strip_prefix("flags:"));
        let flags = u32::from_str_radix(flags.unwrap_or("0").trim(), 8).unwrap();
        let place = std::fs::read_link(entry.path()).unwrap_or_default();
        // The last two bits say whether it is only to read. What has no complete path is no file: a pipe, the network.
        if flags & 3 != 0 && place.is_absolute() {
            files.push(place);
        }
    }
    files
}

#[test]
fn thr_4_8_it_writes_only_in_its_storage_and_starts_no_other_program() {
    let folder = Folder::new();
    for place in ["home", "temporary"] {
        std::fs::create_dir(folder.path.join(place)).unwrap();
    }
    folder.start().stop_in_order();
    std::fs::remove_dir_all(folder.data()).unwrap();
    let before = outside(&folder);
    let mut service = folder.begin();
    let ready = service.until_ready();
    assert!(ready.last().unwrap().code().is_none(), "{ready:?}");
    for request in [
        "GET /readyz HTTP/1.1",
        "GET /healthz HTTP/1.1",
        "GET /a HTTP/1.1",
    ] {
        service.ask(request);
    }
    for file in open(&service) {
        let is_ours = file.starts_with(folder.data()) || file.starts_with("/dev");
        assert!(is_ours, "{}", file.display());
    }
    let process = format!("/proc/{}", service.process.id());
    let tasks = std::fs::read_dir(Path::new(&process).join("task")).unwrap();
    for task in tasks {
        let children = std::fs::read_to_string(task.unwrap().path().join("children"));
        assert_eq!(children.unwrap_or_default(), "");
    }
    // The eighth number after the name is that of the pages of the children that have ended: none ever did.
    let about = std::fs::read_to_string(Path::new(&process).join("stat")).unwrap();
    let (_, numbers) = about.rsplit_once(") ").unwrap();
    assert_eq!(numbers.split(' ').nth(8), Some("0"), "{about}");
    service.stop_in_order();
    assert_eq!(outside(&folder), before);
}

const HEALTH: &[u8] = b"GET /healthz HTTP/1.1\r\nHost: a\r\n\r\n";
const READY: &[u8] = b"GET /readyz HTTP/1.1\r\nHost: a\r\nConnection: close\r\n\r\n";

/// Takes every place but one, each with a request that was answered, and the last one without saying anything.
fn take(service: &Service, places: usize) -> Vec<TcpStream> {
    let mut taken: Vec<TcpStream> = (1..places)
        .map(|_| {
            let mut stream = service.connect().unwrap();
            assert!(!is_last(&mut stream));
            stream
        })
        .collect();
    taken.push(service.connect().unwrap());
    taken
}

/// Asks, and says whether that is the last answer of the connection.
fn is_last(stream: &mut TcpStream) -> bool {
    stream.write_all(HEALTH).unwrap();
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        let mut one = [0];
        stream.read_exact(&mut one).unwrap();
        head.extend(one);
    }
    let head = String::from_utf8(head).unwrap();
    assert!(head.starts_with("HTTP/1.1 200 OK\r\n"), "{head}");
    head.contains("connection: close\r\n")
}

/// Whoever comes waits until another one is answered, which then has to go. The storage has its files all the time.
fn next_one_waits(service: &Service, places: usize) {
    let mut taken = take(service, places);
    let mut next = service.connect().unwrap();
    next.write_all(READY).unwrap();
    next.set_nonblocking(true).unwrap();
    let nothing = next.read(&mut [0]).unwrap_err();
    assert_eq!(nothing.kind(), ErrorKind::WouldBlock);
    next.set_nonblocking(false).unwrap();
    // It asks without end, and stops only when it has to go.
    wait_until("every place is taken", || is_last(&mut taken[0]));
    // It is the first one that asks for it, so the storage is tried now.
    assert_eq!(Answer::read(next, service.folder).state, "200");
}

#[test]
fn thr_4_5_with_every_place_taken_the_next_one_waits_and_the_storage_is_written() {
    let folder = Folder::new();
    let service = folder.start();
    next_one_waits(&service, 500);
    service.stop_in_order();
}

/// Starts it in a shell that has done this before.
fn begin_after(folder: &Folder, before: &str) -> Command {
    let mut shell = Command::new("sh");
    let order = format!("{before}; exec \"$0\" serve --config nucifraga.toml");
    shell
        .args(["-c", &order, PROGRAM])
        .current_dir(&folder.path)
        .env("LC_ALL", "C");
    shell
}

#[test]
fn thr_4_5_with_few_files_it_has_fewer_places_and_says_so() {
    let folder = Folder::new();
    folder.start().stop_in_order();
    let mut service = folder.begin_as(begin_after(&folder, "ulimit -n 256"));
    let lines = service.until_ready();
    let message = lines[0].message();
    let begins = "The system lets Nucifraga open few files: it will attend ";
    let places = message.strip_prefix(begins).unwrap();
    let places = places
        .strip_suffix(" connections at once, and not 500.")
        .unwrap();
    assert_eq!(lines[0].get("level"), Some("warn"));
    let places: usize = places.parse().unwrap();
    assert!((150..=192).contains(&places), "{places}");
    next_one_waits(&service, places);
    service.stop_in_order();
}

/// Once it serves, the system lets it open no more files. It goes on, says it once, and lets others in when there is room.
#[test]
fn thr_4_5_without_files_for_whoever_comes_it_goes_on_and_says_it_once() {
    let folder = Folder::new();
    let mut service = folder.start();
    let mut fewer = Command::new("prlimit");
    let process = service.process.id().to_string();
    fewer.args(["--pid", &process, "--nofile=40"]);
    assert!(fewer.status().unwrap().success());
    let many: Vec<_> = (0..60).map(|_| service.connect().unwrap()).collect();
    let line = service.line().unwrap();
    assert!(
        line.message()
            .starts_with("The system lets nobody else connect:")
    );
    assert_eq!(line.get("level"), Some("error"));
    drop(many);
    assert_eq!(service.ask("GET /healthz HTTP/1.1").state, "200");
    service.stop();
    let (exit, lines) = service.end();
    assert_eq!(exit, Some(0));
    let messages: Vec<&str> = lines.iter().map(|line| line.message()).collect();
    assert_eq!(messages, ["Nucifraga stopped in order."]);
}

/// Its standard output is a pipe that is full and that nobody reads: it starts, answers and ends in its time.
#[test]
fn ops_2_3_with_nobody_reading_the_log_it_serves_and_ends() {
    let folder = Folder::new();
    folder.start().stop_in_order();
    let (reads, mut fills) = std::io::pipe().unwrap();
    // A pipe of Linux has 64 KiB, unless somebody changes it.
    fills.write_all(&[b' '; 64 * 1024]).unwrap();
    let mut program = folder.command("serve");
    let mut process = program.stdout(fills).spawn().unwrap();
    wait_until("it is ready", || {
        assert!(process.try_wait().unwrap().is_none());
        folder.probe().status.code() == Some(0)
    });
    // Its first line is still waiting to be written.
    let since = Instant::now();
    super::process::signal(&process, "TERM");
    assert_eq!(exit(&mut process), Some(0));
    assert!(since.elapsed() < Duration::from_secs(30));
    drop(reads);
}

/// The system says at once how many threads a process has and which signals it listens to. The log has one of its own, and so
/// would the library: none is ever seen before it listens.
#[test]
fn ops_1_2_it_listens_to_who_stops_it_before_the_log_and_before_it_has_threads() {
    const TERM: u32 = 15;
    let folder = Folder::new();
    // Each one is seen only at some moments, so several are started, until one is seen with only one thread.
    let (mut starts, mut seen_alone) = (0, false);
    wait_until("it listens with only one thread", || {
        let mut service = folder.begin();
        let about = format!("/proc/{}/status", service.process.id());
        let mut listens = false;
        while !listens && service.process.try_wait().unwrap().is_none() {
            let about = std::fs::read_to_string(&about).unwrap();
            let field = |name: &str| {
                let line = about.lines().find_map(|line| line.strip_prefix(name));
                line.unwrap_or("0").trim().to_owned()
            };
            let threads: usize = field("Threads:").parse().unwrap();
            let heard = u64::from_str_radix(&field("SigCgt:"), 16).unwrap();
            listens = heard & (1 << (TERM - 1)) != 0;
            assert!(
                listens || threads <= 1,
                "{threads} threads, and nobody listens"
            );
            seen_alone |= listens && threads == 1;
        }
        starts += 1;
        seen_alone && starts >= 20
    });
}
