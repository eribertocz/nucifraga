//! Where the service listens, and with what it proves who it is.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::{Path, PathBuf};

use nucifraga_api::{Certificate, CertificateFault};
use nucifraga_contracts::Hash;
use toml::Value as Written;
use zeroize::Zeroizing;

use super::agreement::right;
use super::document::{Document, Position};
use super::faults::secret_file;
use super::files;
use super::keys::{KEYS, Need};
use super::names::{ADDRESS, LISTEN_ADDRESS, LISTEN_PORT, TLS_CERTIFICATE, TLS_KEY};
use crate::answer::Fault;
use crate::named::find;

/// What a configuration says of the door.
pub(crate) struct Listening {
    /// The public address, as it was written.
    pub(crate) address: String,
    /// Where it listens.
    pub(crate) place: SocketAddr,
    /// Without them it speaks without encryption, only on the computer itself (DEL-4.3).
    pub(crate) files: Option<CertificateFiles>,
}

impl Listening {
    /// Those without which it is not known where it listens.
    pub(super) const KEYS: [&str; 3] = [ADDRESS, LISTEN_ADDRESS, LISTEN_PORT];

    /// Nothing, if one of its keys is missing or does not have its form.
    pub(super) fn of(document: &Document) -> Option<Self> {
        let table = &document.table;
        let ip = match find(table, LISTEN_ADDRESS) {
            Some(_) => right(table, LISTEN_ADDRESS)?.as_str()?,
            None => default(LISTEN_ADDRESS)?,
        };
        let port = match find(table, LISTEN_PORT) {
            Some(_) => right(table, LISTEN_PORT)?.as_integer()?.try_into().ok()?,
            None => default(LISTEN_PORT)?.parse().ok()?,
        };
        Some(Self {
            address: right(table, ADDRESS)?.as_str()?.to_owned(),
            place: SocketAddr::new(ip.parse().ok()?, port),
            files: CertificateFiles::of(document),
        })
    }

    /// Where whoever is on this computer finds it: what listens on every address is also on that of the computer itself.
    pub(crate) fn near(&self) -> SocketAddr {
        let ip = match self.place.ip() {
            IpAddr::V4(ip) if ip.is_unspecified() => Ipv4Addr::LOCALHOST.into(),
            IpAddr::V6(ip) if ip.is_unspecified() => Ipv6Addr::LOCALHOST.into(),
            ip => ip,
        };
        SocketAddr::new(ip, self.place.port())
    }

    /// Its name in the network, with its port if the address has one.
    pub(crate) fn name(&self) -> &str {
        let name = self.address.split_once("://");
        name.map_or(self.address.as_str(), |(_, name)| name)
    }
}

/// What the table of keys gives if nobody writes one.
fn default(name: &str) -> Option<&'static str> {
    let key = KEYS.iter().find(|key| key.name == name)?;
    match key.need {
        Need::Default(value) => Some(value),
        _ => None,
    }
}

/// The two files, which are read again while it serves (CFG-1.2).
#[derive(Clone, Debug)]
pub(crate) struct CertificateFiles {
    certificate: PathBuf,
    key: PathBuf,
    /// Where each one is in the configuration.
    positions: [Position; 2],
}

/// What both held at once.
pub(crate) struct CertificateContent {
    certificate: Zeroizing<Vec<u8>>,
    key: Zeroizing<Vec<u8>>,
}

impl CertificateFiles {
    /// Nothing, if one of the two is not written: that is another fault.
    pub(super) fn of(document: &Document) -> Option<Self> {
        let path = |name| {
            find(&document.table, name)
                .and_then(Written::as_str)
                .map(PathBuf::from)
        };
        Some(Self {
            certificate: path(TLS_CERTIFICATE)?,
            key: path(TLS_KEY)?,
            positions: [TLS_CERTIFICATE, TLS_KEY].map(|name| document.position(name)),
        })
    }

    /// That one of them does not serve, by its key of the configuration.
    pub(crate) fn fault(&self, name: &str) -> Fault {
        let [certificate, key] = self.positions.clone();
        let position = if name == TLS_KEY { key } else { certificate };
        secret_file(position, name)
    }

    /// Reads both.
    ///
    /// # Errors
    ///
    /// One cannot be read: this is its key of the configuration.
    pub(crate) fn read(&self) -> Result<CertificateContent, &'static str> {
        let read = |path: &Path, name| files::read(path).map_err(|_| name);
        Ok(CertificateContent {
            certificate: read(&self.certificate, TLS_CERTIFICATE)?,
            key: read(&self.key, TLS_KEY)?,
        })
    }
}

impl CertificateContent {
    /// The certificate, with its key.
    ///
    /// # Errors
    ///
    /// One of the two does not serve: this is its key of the configuration.
    pub(crate) fn certificate(&self) -> Result<Certificate, &'static str> {
        let read = Certificate::of_pem(&self.certificate, &self.key);
        read.map_err(|fault| match fault {
            CertificateFault::Certificate => TLS_CERTIFICATE,
            CertificateFault::Key => TLS_KEY,
        })
    }

    /// To know later whether they changed, without keeping the key.
    pub(crate) fn hashes(&self) -> [Hash; 2] {
        [&self.certificate, &self.key].map(|content| Hash::of_bytes(content))
    }
}
