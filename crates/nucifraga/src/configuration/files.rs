//! The files that a configuration names. They are read and never written, and what they hold is erased from memory.

use std::fs::{self, File, Metadata};
use std::io::{self, Read};
use std::path::Path;

use nucifraga_store::InstallationKey;
use zeroize::Zeroizing;

/// No configuration, secret or list of authorities is larger.
const LARGEST: u64 = 1 << 20;

/// What a file has to hold.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Content {
    /// 32 bytes in 64 hexadecimal digits, on one line (FMT-5.5).
    Key,
    /// A secret of others: anything but nothing.
    Secret,
    /// One or more certificates, in PEM.
    Certificates,
    /// A private key, in PEM.
    PrivateKey,
}

impl Content {
    /// Whether only the account of Nucifraga should read it.
    pub(super) fn is_private(self) -> bool {
        self != Self::Certificates
    }

    pub(super) fn admits(self, bytes: &[u8]) -> bool {
        match self {
            Self::Key => InstallationKey::of_file(bytes).is_some(),
            Self::Secret => !bytes.trim_ascii().is_empty(),
            Self::Certificates => is_pem(bytes, "CERTIFICATE-----"),
            Self::PrivateKey => is_pem(bytes, "PRIVATE KEY-----"),
        }
    }
}

/// Whether it begins and ends something of a kind, in lines of their own: a file that was cut has no end.
fn is_pem(bytes: &[u8], kind: &str) -> bool {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return false;
    };
    let mut lines = text.lines().map(str::trim_end);
    let mut has = |word: &str| lines.any(|line| line.starts_with(word) && line.ends_with(kind));
    has("-----BEGIN ") && has("-----END ")
}

/// Reads a whole file.
pub(super) fn read(path: &Path) -> io::Result<Zeroizing<Vec<u8>>> {
    // Before opening it: a pipe would wait for whoever writes in it.
    let length = fs::metadata(path).and_then(regular)?.len();
    if length > LARGEST {
        return Err(io::ErrorKind::FileTooLarge.into());
    }
    // With all its room from the beginning, it never moves and leaves no copy behind.
    let room = usize::try_from(length)
        .unwrap_or_default()
        .saturating_add(1);
    let mut content = Zeroizing::new(Vec::with_capacity(room));
    File::open(path)?.take(length).read_to_end(&mut content)?;
    Ok(content)
}

/// The key that a file holds. Nothing, if it cannot be read or holds anything else.
pub fn installation_key(path: &Path) -> Option<InstallationKey> {
    InstallationKey::of_file(&read(path).ok()?)
}

fn regular(metadata: Metadata) -> io::Result<Metadata> {
    if metadata.is_file() {
        Ok(metadata)
    } else {
        Err(io::ErrorKind::InvalidInput.into())
    }
}

/// Whether other accounts of the computer may read it. Windows does not say it in the mode of the file (FMT-5.5).
#[cfg(unix)]
pub(super) fn others_can_read(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    const OTHERS: u32 = 0o044;
    fs::metadata(path).is_ok_and(|metadata| metadata.permissions().mode() & OTHERS != 0)
}

#[cfg(not(unix))]
pub(super) fn others_can_read(_: &Path) -> bool {
    false
}
