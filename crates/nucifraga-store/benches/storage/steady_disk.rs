//! The disk of the computer, whose flushes always take the same.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use nucifraga_store::{Created, Disk, SystemDisk, Thing};

/// Near what a flush takes on a fast disk.
const FLUSH: Duration = Duration::from_micros(100);

/// What a true flush takes changes by a fifth from one run to the next, which hides a program 10 % slower. Here each one
/// has a fixed price: one flush more is seen, and so is all the rest that the program does.
pub(crate) struct SteadyDisk;

/// Waits without sleeping, because the system wakes whoever sleeps when it likes.
fn flushed() {
    let begun = Instant::now();
    while begun.elapsed() < FLUSH {
        std::hint::spin_loop();
    }
}

impl Disk for SteadyDisk {
    fn create(&self, path: &Path, content: &[u8]) -> io::Result<Created> {
        SystemDisk.create(path, content)
    }

    fn flush(&self, file: Created) -> io::Result<()> {
        drop(file);
        flushed();
        Ok(())
    }

    fn flush_file(&self, path: &Path) -> io::Result<()> {
        SystemDisk.look(path)?;
        flushed();
        Ok(())
    }

    fn link(&self, from: &Path, to: &Path) -> io::Result<()> {
        SystemDisk.link(from, to)
    }

    fn replace(&self, from: &Path, to: &Path) -> io::Result<()> {
        SystemDisk.replace(from, to)
    }

    fn move_to(&self, from: &Path, to: &Path) -> io::Result<()> {
        SystemDisk.move_to(from, to)
    }

    fn remove(&self, path: &Path) -> io::Result<()> {
        SystemDisk.remove(path)
    }

    fn make_folder(&self, path: &Path) -> io::Result<()> {
        SystemDisk.make_folder(path)
    }

    fn remove_folder(&self, path: &Path) -> io::Result<()> {
        SystemDisk.remove_folder(path)
    }

    fn flush_folder(&self, path: &Path) -> io::Result<()> {
        SystemDisk.look(path)?;
        flushed();
        Ok(())
    }

    fn names(&self, path: &Path) -> io::Result<Vec<OsString>> {
        SystemDisk.names(path)
    }

    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        SystemDisk.read(path)
    }

    fn target(&self, path: &Path) -> io::Result<Option<PathBuf>> {
        SystemDisk.target(path)
    }

    fn look(&self, path: &Path) -> io::Result<Thing> {
        SystemDisk.look(path)
    }
}
