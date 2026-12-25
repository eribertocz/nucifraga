//! `probe` when nobody answers (OPS-1.2). With a service, it is tried with the program itself.

use std::ffi::OsString;
use std::net::TcpListener;
use std::path::Path;
use std::time::Duration;

use nucifraga_contracts::types::report_1::Report;
use nucifraga_contracts::{Shape, Word};

use super::folder::{Folder, with};
use crate::Ended;
use crate::probe::{LONGEST, probe_in};
use crate::texts::{Catalog, Language};

fn probe(file: &Path, more: &[&str]) -> Ended {
    let mut arguments: Vec<OsString> = vec!["probe".into(), "--config".into(), file.into()];
    arguments.extend(more.iter().map(OsString::from));
    crate::run(&arguments, Language::English).unwrap()
}

#[test]
fn ops_1_2_without_anybody_it_ends_with_1_and_names_the_address() {
    let folder = Folder::new();
    // Nobody listens there once it is free again.
    let place = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = place.local_addr().unwrap().port();
    drop(place);
    let file = folder.configured(&with("server", &format!("listen_port = {port}")));
    let ended = probe(&file, &[]);
    assert_eq!(ended.exit, 1);
    assert_eq!(
        ended.said,
        "NUC_DEL_NOT_ANSWERING Nucifraga does not answer at https://nucifraga.example.com. Nothing was changed. Check whether it is started. If it is, look at its last log line.\n"
    );
    let report = Report::read(probe(&file, &["--json"]).said.as_bytes()).unwrap();
    assert_eq!(report.command.as_str(), "probe");
    assert_eq!(report.exit_code.get(), 1);
    assert_eq!(report.findings.items()[0].about.as_str(), "server.address");
}

#[test]
fn ops_1_2_a_configuration_that_cannot_be_read_gives_1() {
    let folder = Folder::new();
    let wrong = folder.configured("=");
    for file in [folder.path("nothing.toml"), wrong] {
        let ended = probe(&file, &[]);
        assert_eq!(ended.exit, 1);
        assert!(ended.said.starts_with("NUC_DEL_CONFIGURATION "));
        let report = probe(&file, &["--json"]).said;
        let report = Report::read(report.as_bytes()).unwrap();
        assert_eq!(report.exit_code.get(), 1);
    }
    // One that is badly written has the code of every command.
    assert_eq!(probe(&folder.path("a"), &["b"]).exit, 2);
}

#[test]
fn ops_1_2_version_reads_nothing_and_says_the_same_in_both_languages() {
    for system in Language::ALL {
        let run = |more: &[&str]| {
            let arguments = [&["version"], more].concat();
            let arguments: Vec<OsString> = arguments.iter().map(OsString::from).collect();
            crate::run(&arguments, *system).unwrap()
        };
        let ended = run(&[]);
        assert_eq!((ended.said.as_str(), ended.exit), ("nucifraga 0.1.0\n", 0));
        let report = Report::read(run(&["--json"]).said.as_bytes()).unwrap();
        assert_eq!(report.command.as_str(), "version");
        assert_eq!(report.version.as_str(), "0.1.0");
        assert_eq!(run(&["--config", "a"]).exit, 2);
    }
}

/// The disk of its file hangs. The thread that asks for it is left behind.
#[test]
fn ops_1_2_a_file_that_does_not_arrive_is_not_waited_for() {
    assert!(LONGEST < Duration::from_secs(5));
    let (answer, language) = probe_in(Duration::from_millis(1), Path::new("a.toml"), |_| {
        loop {
            std::thread::park();
        }
    });
    assert_eq!((answer.exit(), language), (1, None));
    let said = answer.sentences(&Catalog::of(Language::English).unwrap());
    let begins = "NUC_DEL_CONFIGURATION The configuration file a.toml cannot be read.";
    assert!(said.unwrap().starts_with(begins));
}
