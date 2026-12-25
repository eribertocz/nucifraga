//! What the system sees that it does (THR-4.8).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::process::{Folder, Service};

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

/// Until documents are supported nobody reads them (ARC-1.7).
#[test]
fn arc_1_7_no_reader_of_documents_is_among_what_is_delivered() {
    let notices = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../NOTICES");
    let notices = std::fs::read_to_string(notices).unwrap();
    let names = notices.lines().filter_map(|line| line.strip_prefix("- "));
    let names: Vec<&str> = names.filter_map(|name| name.split(' ').next()).collect();
    assert!(names.contains(&"rustls"));
    for reader in [
        "calamine",
        "csv",
        "docx",
        "epub",
        "html5ever",
        "image",
        "lopdf",
        "ooxml",
        "pdf",
        "png",
        "quick-xml",
        "roxmltree",
        "scraper",
        "tar",
        "umya",
        "xml",
        "zip",
    ] {
        let found = names.iter().find(|name| name.starts_with(reader));
        assert_eq!(found, None);
    }
}
