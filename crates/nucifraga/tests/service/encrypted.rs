//! The service with a certificate (THR-4.2).

use std::io::{Read, Write};
#[cfg(unix)]
use std::time::{Duration, Instant};

use nucifraga_api::doubles::InventedCertificate;

use super::process::Folder;

fn encrypted() -> Folder {
    let lines = "listen_address = \"0.0.0.0\"\ntls_certificate = '{folder}/tls.crt'\ntls_key = '{folder}/tls.key'";
    let folder = Folder::with("https://nucifraga.example.com", lines);
    write(&folder, 1);
    folder
}

fn write(folder: &Folder, number: u8) {
    let invented = InventedCertificate::new(number).unwrap();
    std::fs::write(folder.path.join("tls.crt"), invented.certificate).unwrap();
    std::fs::write(folder.path.join("tls.key"), invented.key).unwrap();
}

#[test]
fn thr_4_2_with_a_certificate_it_speaks_only_with_encryption() {
    let folder = encrypted();
    let service = folder.start();
    let probe = service.folder.probe();
    assert_eq!(probe.status.code(), Some(0), "{probe:?}");
    let mut plain = service.connect().unwrap();
    plain
        .write_all(b"GET /healthz HTTP/1.1\r\nHost: a\r\n\r\n")
        .unwrap();
    let mut said = Vec::new();
    plain.read_to_end(&mut said).unwrap_or_default();
    // An alert of TLS, and never HTTP.
    assert!(matches!(said.first(), None | Some(21)), "{said:?}");
    service.stop_in_order();
}

#[cfg(unix)]
#[test]
fn cfg_1_2_a_certificate_that_does_not_serve_is_told_and_the_one_before_goes_on() {
    let folder = encrypted();
    let mut service = folder.start();
    std::fs::write(service.folder.path.join("tls.key"), "").unwrap();
    let since = Instant::now();
    super::process::signal(&service.process, "HUP");
    let line = service.line().unwrap();
    // It is for the signal: by time it would be said after a minute.
    assert!(since.elapsed() < Duration::from_secs(30));
    assert_eq!(
        line.message(),
        "server.tls_key could not be read again. The earlier one stays in use."
    );
    assert_eq!(line.get("level"), Some("error"));
    assert_eq!(service.folder.probe().status.code(), Some(0));
    service.stop_in_order();
}

#[test]
fn thr_4_2_with_a_certificate_that_is_not_that_of_its_key_it_does_not_start() {
    let folder = encrypted();
    let other = InventedCertificate::new(2).unwrap().key;
    std::fs::write(folder.path.join("tls.key"), other).unwrap();
    let (exit, lines) = folder.refused();
    assert_eq!(exit, 3);
    assert_eq!(lines.len(), 1);
    let message = lines[0].message();
    assert!(message.starts_with("The file of server.tls_key cannot be read,"));
    assert!(!folder.data().exists());
}
