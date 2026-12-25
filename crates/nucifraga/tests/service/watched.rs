//! What the system sees that it does (THR-4.8).

use std::collections::BTreeMap;
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

use super::process::{Answer, Folder, PROGRAM, Service};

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

/// Whoever comes when every place is taken waits, and is answered when one is free. Meanwhile the storage has its files.
#[test]
fn thr_4_5_with_every_place_taken_the_next_one_waits_and_the_storage_is_written() {
    const PLACES: usize = 500;
    let folder = Folder::new();
    let service = folder.start();
    let request = b"GET /healthz HTTP/1.1\r\nHost: a\r\n\r\n";
    let mut taken = Vec::new();
    for _ in 0..PLACES {
        let mut stream = service.connect().unwrap();
        stream.write_all(request).unwrap();
        let mut begins = [0; 15];
        stream.read_exact(&mut begins).unwrap();
        assert_eq!(&begins, b"HTTP/1.1 200 OK");
        taken.push(stream);
    }
    let mut next = service.connect().unwrap();
    let ready = b"GET /readyz HTTP/1.1\r\nHost: a\r\nConnection: close\r\n\r\n";
    next.write_all(ready).unwrap();
    // Another one that has its place is answered first.
    let last = taken.last_mut().unwrap();
    last.write_all(request).unwrap();
    let mut rest = [0; 100];
    assert!(last.read(&mut rest).unwrap() > 0);
    next.set_nonblocking(true).unwrap();
    let nothing = next.read(&mut rest).unwrap_err();
    assert_eq!(nothing.kind(), ErrorKind::WouldBlock);
    next.set_nonblocking(false).unwrap();
    drop(taken.pop());
    // It is the first one that asks for it, so the storage is tried now.
    assert_eq!(Answer::read(next, &folder).state, "200");
    service.stop_in_order();
}

/// The system lets it open only a few files. It goes on, says it once, and lets others in when there is room.
#[test]
fn thr_4_5_without_files_for_whoever_comes_it_goes_on_and_says_it_once() {
    let folder = Folder::new();
    folder.start().stop_in_order();
    let mut few = Command::new("sh");
    let serve = "ulimit -n 40; exec \"$0\" serve --config nucifraga.toml";
    few.args(["-c", serve, PROGRAM])
        .current_dir(&folder.path)
        .env("LC_ALL", "C");
    let mut service = folder.begin_as(few);
    let ready = service.until_ready();
    assert!(ready.last().unwrap().code().is_none(), "{ready:?}");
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
