//! Which disks are of the network (STO-1.4).

#[cfg(any(target_os = "linux", windows))]
use std::path::Path;

use super::invented::Scratch;
use crate::is_of_the_network;
#[cfg(target_os = "linux")]
use crate::network::mounted;

#[cfg(target_os = "linux")]
const MOUNTED: &str = "\
22 1 254:0 / / rw,relatime shared:1 - ext4 /dev/vda rw
23 22 0:21 / /proc rw - proc proc rw
30 22 0:40 / /srv rw,relatime shared:2 master:1 - nfs4 files:/srv rw,vers=4.2
31 30 254:16 / /srv/local rw - xfs /dev/vdb rw
32 22 0:41 / /mnt/two\\040words\\134 rw - cifs //files/a rw
33 22 0:42 / /over rw - nfs files:/a rw
34 33 254:32 / /over rw - ext4 /dev/vdc rw
35 22 0:43 / /home/one rw - fuse.sshfs one@files: rw
36 22 0:44 / /apart rw - fuse.gocryptfs /a rw
a line that is not understood
";

#[cfg(target_os = "linux")]
#[test]
fn sto_1_4_the_nearest_thing_that_is_mounted_says_whether_a_folder_is_of_the_network() {
    for (folder, expected) in [
        ("/var/lib/nucifraga", false),
        ("/srv", true),
        ("/srv/nucifraga", true),
        ("/srvother", false),
        ("/srv/local/nucifraga", false),
        ("/mnt/two words\\/a", true),
        ("/mnt/two words", false),
        ("/over/a", false),
        ("/home/one/a", true),
        ("/apart/a", false),
    ] {
        let found = mounted::is_of_the_network(MOUNTED, Path::new(folder));
        assert_eq!(found, expected, "{folder}");
    }
    assert!(!mounted::is_of_the_network("", Path::new("/srv")));
}

/// The folder of the tests is on a disk of the computer, on every system that runs them.
#[test]
fn sto_1_4_a_disk_of_the_computer_is_not_of_the_network() {
    let scratch = Scratch::new();
    assert!(!is_of_the_network(scratch.path()));
    assert!(!is_of_the_network(&scratch.path().join("not/there/yet")));
}

#[cfg(windows)]
#[test]
fn sto_1_4_in_windows_what_another_computer_shares_is_of_the_network() {
    assert!(is_of_the_network(Path::new(r"\\files\share\nucifraga")));
    assert!(is_of_the_network(Path::new(r"\\localhost\C$\Windows")));
}
