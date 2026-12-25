//! The certificate that is changed while it serves (CFG-1.2, THR-4.2).

use std::path::PathBuf;

use nucifraga_api::doubles::InventedCertificate;
use tokio::sync::watch;
use tokio::time::Instant;

use crate::configuration::{CertificateFiles, examine};
use crate::serve::renewal::{Renewal, Why, renew};
use crate::serve::signals::Asks;
use crate::serve::voice::Voice;
use crate::tests::folder::{Folder, REQUIRED, complete};
use crate::texts::Language;

const CERTIFICATE: &str = "server.tls_certificate";
const KEY: &str = "server.tls_key";

fn files(folder: &Folder) -> CertificateFiles {
    let file: PathBuf = folder.configured(&complete());
    examine(&file).listening().ok().unwrap().files.unwrap()
}

fn write(folder: &Folder, certificate: u8, key: u8) {
    folder.write(
        "tls.crt",
        &InventedCertificate::new(certificate).unwrap().certificate,
    );
    folder.write("tls.key", &InventedCertificate::new(key).unwrap().key);
}

/// What it says of the files, and whether another certificate is in use.
fn again(
    files: &CertificateFiles,
    renewal: &mut Renewal,
    used: &mut watch::Receiver<nucifraga_api::Certificate>,
    why: Why,
) -> (Result<(), &'static str>, bool) {
    let told = renewal.again(files.read(), why);
    let is_new = used.has_changed().unwrap();
    used.mark_unchanged();
    (told, is_new)
}

#[test]
fn thr_4_2_what_changes_is_used_and_what_does_not_is_not_read_again() {
    let folder = Folder::new();
    let files = files(&folder);
    let mut renewal = Renewal::new(files.clone()).unwrap();
    let mut used = renewal.certificate();
    let mut again = |why| again(&files, &mut renewal, &mut used, why);
    assert_eq!(again(Why::Time), (Ok(()), false));
    assert_eq!(again(Why::Asked), (Ok(()), true));
    write(&folder, 2, 2);
    assert_eq!(again(Why::Time), (Ok(()), true));
    assert_eq!(again(Why::Time), (Ok(()), false));
}

/// Whoever renews them writes one after the other, and it may be looked at between both.
#[test]
fn eng_1_15_a_renewal_that_is_half_written_leaves_the_one_before_and_is_told_once() {
    let folder = Folder::new();
    let files = files(&folder);
    let mut renewal = Renewal::new(files.clone()).unwrap();
    let mut used = renewal.certificate();
    let mut again = |why| again(&files, &mut renewal, &mut used, why);
    write(&folder, 2, 1);
    assert_eq!(again(Why::Time), (Err(KEY), false));
    assert_eq!(again(Why::Time), (Ok(()), false));
    // Whoever asks is always answered.
    assert_eq!(again(Why::Asked), (Err(KEY), false));
    write(&folder, 2, 2);
    assert_eq!(again(Why::Time), (Ok(()), true));
    folder.write("tls.crt", "");
    assert_eq!(again(Why::Time), (Err(CERTIFICATE), false));
    for (file, key) in [("tls.key", KEY), ("tls.crt", CERTIFICATE)] {
        write(&folder, 2, 2);
        std::fs::remove_file(folder.path(file)).unwrap();
        assert_eq!(again(Why::Time), (Err(key), false));
        assert_eq!(again(Why::Time), (Ok(()), false));
    }
    write(&folder, 2, 2);
    assert_eq!(again(Why::Time), (Ok(()), true));
}

#[test]
fn thr_4_2_it_does_not_begin_with_one_that_does_not_serve() {
    let folder = Folder::new();
    let files = files(&folder);
    write(&folder, 1, 2);
    assert!(Renewal::new(files.clone()).is_err());
    std::fs::remove_file(folder.path("tls.crt")).unwrap();
    assert!(Renewal::new(files).is_err());
    let without = folder.configured(REQUIRED);
    assert!(examine(&without).listening().ok().unwrap().files.is_none());
}

/// Nobody asks: Windows has no signal for it.
struct Nobody;

impl Asks for Nobody {
    async fn wait(&mut self) {
        std::future::pending().await
    }
}

#[tokio::test(start_paused = true)]
async fn cfg_1_2_without_anybody_asking_it_is_read_again_each_minute() {
    let folder = Folder::new();
    let renewal = Renewal::new(files(&folder)).unwrap();
    let mut used = renewal.certificate();
    let voice = Voice::of(Language::English).unwrap();
    let mut nobody = Nobody;
    let renews = renew(Some(renewal), &mut nobody, &voice);
    let watches = async {
        for number in 2..4 {
            let since = Instant::now();
            write(&folder, number, number);
            used.changed().await.unwrap();
            assert_eq!(since.elapsed().as_secs(), 60);
        }
    };
    tokio::select! {
        never = renews => match never {},
        () = watches => {}
    }
}
