//! The certificate that is changed without a restart (CFG-1.2, THR-4.2).

use std::convert::Infallible;
use std::time::Duration;

use nucifraga_api::Certificate;
use nucifraga_contracts::Hash;
use tokio::sync::watch;
use tokio::task::spawn_blocking;
use tokio::time::sleep;

use super::signals::Asks;
use super::voice::Voice;
use crate::answer::Fault;
use crate::configuration::{CertificateContent, CertificateFiles};

/// Between two looks at the files.
const EACH: Duration = Duration::from_secs(60);

/// Why the files are read again.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Why {
    /// Somebody asked for it.
    Asked,
    /// It was time.
    Time,
}

/// What a reading gives, or the key of the configuration whose file cannot be read.
type Read<T> = Result<T, &'static str>;

/// The files of the certificate and the one that is in use.
pub(super) struct Renewal {
    files: CertificateFiles,
    /// What there was in them the last time, whether or not it served.
    seen: Read<[Hash; 2]>,
    used: watch::Sender<Certificate>,
}

impl Renewal {
    /// Reads the first one.
    ///
    /// # Errors
    ///
    /// One of the files cannot be read, or does not serve.
    pub(super) fn new(files: CertificateFiles) -> Result<Self, Fault> {
        let content = files.read().map_err(|name| files.fault(name))?;
        let used = content.certificate().map_err(|name| files.fault(name))?;
        Ok(Self {
            files,
            seen: Ok(content.hashes()),
            used: watch::Sender::new(used),
        })
    }

    /// The one that is in use, also after it changes.
    pub(super) fn certificate(&self) -> watch::Receiver<Certificate> {
        self.used.subscribe()
    }

    /// Uses what was read. If it was only time, what does not change is not looked at, so that what is wrong is told once.
    ///
    /// # Errors
    ///
    /// The file of this key of the configuration does not serve, and the one before goes on.
    pub(super) fn again(&mut self, read: Read<CertificateContent>, why: Why) -> Read<()> {
        let seen = match &read {
            Ok(content) => Ok(content.hashes()),
            Err(name) => Err(*name),
        };
        if why == Why::Time && seen == self.seen {
            return Ok(());
        }
        self.seen = seen;
        self.used.send_replace(read?.certificate()?);
        Ok(())
    }
}

/// Reads the files each time that somebody asks for it, and each minute.
pub(super) async fn renew(
    renewal: Option<Renewal>,
    reload: &mut impl Asks,
    voice: &Voice,
) -> Infallible {
    let Some(mut renewal) = renewal else {
        // There is nothing to read again, but the signal is still ours: it would end the process.
        loop {
            reload.wait().await;
        }
    };
    loop {
        let why = tokio::select! {
            () = reload.wait() => Why::Asked,
            () = sleep(EACH) => Why::Time,
        };
        let files = renewal.files.clone();
        // A disk may not answer, and whoever stops the service does not wait for it.
        let Ok(read) = spawn_blocking(move || files.read()).await else {
            continue;
        };
        if let Err(name) = renewal.again(read, why) {
            voice.not_renewed(name);
        }
    }
}
