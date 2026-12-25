//! Whether a folder is on a disk of the network, where the lock is not to be trusted (STO-1.4). It is asked of the system
//! without `unsafe`, so on each one in the way that it has.

use std::path::{Path, PathBuf};

/// Whether the system says that a folder, which may not exist yet, is on a disk of the network. What it does not say is not
/// taken for one.
pub fn is_of_the_network(folder: &Path) -> bool {
    let existing = folder.ancestors().find_map(|one| one.canonicalize().ok());
    system::is_of_the_network(&existing.unwrap_or_else(|| PathBuf::from(folder)))
}

/// What Linux writes in `mountinfo`: a line for each thing that is mounted, in their order.
#[cfg(any(target_os = "linux", test))]
pub(crate) mod mounted {
    use std::ffi::OsString;
    use std::path::{Path, PathBuf};

    /// Those of the network, as Linux calls them. Of the ones that a program serves, those that are known.
    const OF_THE_NETWORK: [&str; 25] = [
        "9p",
        "afs",
        "beegfs",
        "ceph",
        "cifs",
        "coda",
        "fuse.ceph-fuse",
        "fuse.curlftpfs",
        "fuse.glusterfs",
        "fuse.rclone",
        "fuse.s3fs",
        "fuse.smbnetfs",
        "fuse.sshfs",
        "gfs2",
        "glusterfs",
        "gpfs",
        "lustre",
        "ncpfs",
        "nfs",
        "nfs4",
        "ocfs2",
        "orangefs",
        "smb2",
        "smb3",
        "smbfs",
    ];

    /// Of what is mounted, the one that holds a folder is the one with the longest path; of two in the same place, the last
    /// one, which hides the other.
    pub(crate) fn is_of_the_network(mountinfo: &str, folder: &Path) -> bool {
        let holds = mountinfo
            .lines()
            .filter_map(place_and_kind)
            .filter(|(place, _)| folder.starts_with(place));
        let nearest = holds.max_by_key(|(place, _)| place.components().count());
        nearest.is_some_and(|(_, kind)| OF_THE_NETWORK.contains(&kind))
    }

    /// Of `36 35 98:0 / /mnt rw - ext4 /dev/sda1 rw`, with any number of things before the hyphen.
    fn place_and_kind(line: &str) -> Option<(PathBuf, &str)> {
        let (place, source) = line.split_once(" - ")?;
        let kind = source.split(' ').next()?;
        Some((unescaped(place.split(' ').nth(4)?)?, kind))
    }

    /// A space, a tab, a line feed and `\` are written as `\` and three octal digits.
    fn unescaped(written: &str) -> Option<PathBuf> {
        let mut parts = written.split('\\');
        let mut path = parts.next()?.as_bytes().to_vec();
        for part in parts {
            let (digits, rest) = part.split_at_checked(3)?;
            path.push(u8::from_str_radix(digits, 8).ok()?);
            path.extend(rest.as_bytes());
        }
        String::from_utf8(path)
            .map(OsString::from)
            .ok()
            .map(PathBuf::from)
    }
}

#[cfg(target_os = "linux")]
mod system {
    use super::{Path, mounted};

    pub(super) fn is_of_the_network(folder: &Path) -> bool {
        let mountinfo = std::fs::read("/proc/self/mountinfo").unwrap_or_default();
        mounted::is_of_the_network(&String::from_utf8_lossy(&mountinfo), folder)
    }
}

/// macOS gives a number of device to each thing that is mounted. That of a disk of the computer is in `/dev`, and that of
/// one of the network is invented when it is mounted.
#[cfg(target_os = "macos")]
mod system {
    use super::Path;
    use std::os::unix::fs::{FileTypeExt, MetadataExt};

    pub(super) fn is_of_the_network(folder: &Path) -> bool {
        let (Ok(folder), Ok(devices)) = (folder.metadata(), Path::new("/dev").read_dir()) else {
            return false;
        };
        let devices = devices.filter_map(|device| device.ok()?.metadata().ok());
        let mut disks = devices.filter(|device| device.file_type().is_block_device());
        !disks.any(|disk| disk.rdev() == folder.dev())
    }
}

/// A complete path of Windows says the computer that shares it, also when it was reached by a letter.
#[cfg(windows)]
mod system {
    use super::Path;
    use std::path::{Component, Prefix};

    pub(super) fn is_of_the_network(folder: &Path) -> bool {
        match folder.components().next() {
            Some(Component::Prefix(prefix)) => {
                matches!(prefix.kind(), Prefix::UNC(..) | Prefix::VerbatimUNC(..))
            }
            _ => false,
        }
    }
}
