//! A trial of #69, not to be merged: what each call to the disk costs on each system, and whether several flushes at once
//! cost less. `cargo bench --bench flushes -- <objects> <folder>...`, with
//! a folder of each disk. All that it writes is invented.

/// Of the bench `load`.
mod load {
    pub(crate) mod state;
}

use std::collections::BTreeMap;
use std::error::Error;
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use load::state::{key, outside, write};
use nucifraga_store::{
    BackupOrder, Created, Damage, Disk, Kept, Place, RestoreOrder, SystemDisk, Thing, back_up,
    restore,
};

type Outcome<T> = Result<T, Box<dyn Error>>;

const IN_A_ROUND: usize = 64;
/// Three runs of each, in mixed order.
const ORDER: [usize; 12] = [1, 2, 4, 8, 8, 4, 2, 1, 2, 8, 1, 4];
/// No run begins after this, so that the job ends by itself and says what it did not do.
const LAST_BEGINNING: Duration = Duration::from_secs(12 * 60);
const FILES_APART: usize = 512;
const BYTES_APART: usize = 9_000;

#[derive(Default)]
struct Calls(Mutex<BTreeMap<&'static str, Vec<Duration>>>);

impl Calls {
    fn timed<T>(&self, name: &'static str, act: impl FnOnce() -> T) -> T {
        let begun = Instant::now();
        let done = act();
        let took = begun.elapsed();
        let mut calls = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        calls.entry(name).or_default().push(took);
        done
    }

    fn print(&self, of: &str) {
        let mut calls = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        for (name, times) in calls.iter_mut() {
            times.sort_unstable();
            let at = |part: usize| {
                let place = times.len().saturating_mul(part) / 100;
                times.get(place).map_or(0, Duration::as_micros)
            };
            let total: Duration = times.iter().sum();
            println!(
                "call|{of}|{name}|{}|{:.3}|{}|{}",
                times.len(),
                total.as_secs_f64(),
                at(50),
                at(95)
            );
        }
    }
}

/// Does the same with each thing, by some threads, and ends when all have ended.
fn at_once<T: Send>(
    threads: usize,
    things: Vec<T>,
    act: impl Fn(T) -> io::Result<()> + Sync,
) -> io::Result<()> {
    let threads = threads.min(things.len());
    let things = Mutex::new(things.into_iter());
    let next = || things.lock().unwrap_or_else(PoisonError::into_inner).next();
    let work = || {
        while let Some(thing) = next() {
            act(thing)?;
        }
        Ok(())
    };
    thread::scope(|scope| {
        let begun: Vec<_> = (0..threads).map(|_| scope.spawn(work)).collect();
        let ended = begun.into_iter().map(|one| {
            let ended = one.join();
            ended.unwrap_or_else(|_| Err(io::Error::other("a flush did not end")))
        });
        ended.fold(Ok(()), |all, one| all.and(one))
    })
}

#[derive(Default)]
struct Waiting {
    files: Vec<Created>,
    folders: Vec<PathBuf>,
}

/// The disk of the computer, that flushes what is copied in rounds. The names that make a copy good wait for all of them.
struct Rounds {
    threads: usize,
    calls: Arc<Calls>,
    waiting: Mutex<Waiting>,
}

impl Rounds {
    fn flush_waiting(&self) -> io::Result<()> {
        let mut waiting = self.waiting.lock().unwrap_or_else(PoisonError::into_inner);
        let Waiting { files, folders } = std::mem::take(&mut *waiting);
        self.calls.timed("(rounds of files)", || {
            at_once(self.threads, files, |file| {
                self.calls
                    .timed("flush and close file", || SystemDisk.flush(file))
            })
        })?;
        self.calls.timed("(rounds of folders)", || {
            at_once(self.threads, folders, |folder| self.folder(&folder))
        })
    }

    fn folder(&self, path: &Path) -> io::Result<()> {
        self.calls
            .timed("flush folder", || SystemDisk.flush_folder(path))
    }

    /// First whatever waits is on disk.
    fn after_all<T>(
        &self,
        name: &'static str,
        act: impl FnOnce() -> io::Result<T>,
    ) -> io::Result<T> {
        self.flush_waiting()?;
        self.calls.timed(name, act)
    }
}

impl Disk for Rounds {
    fn create(&self, path: &Path, content: &[u8]) -> io::Result<Created> {
        self.calls
            .timed("create and write", || SystemDisk.create(path, content))
    }

    fn flush(&self, file: Created) -> io::Result<()> {
        let mut waiting = self.waiting.lock().unwrap_or_else(PoisonError::into_inner);
        waiting.files.push(file);
        let is_round = waiting.files.len() >= IN_A_ROUND;
        drop(waiting);
        if is_round {
            self.flush_waiting()
        } else {
            Ok(())
        }
    }

    fn flush_file(&self, path: &Path) -> io::Result<()> {
        self.after_all("flush file by its path", || SystemDisk.flush_file(path))
    }

    fn link(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.after_all("link", || SystemDisk.link(from, to))
    }

    fn replace(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.after_all("rename", || SystemDisk.replace(from, to))
    }

    fn move_to(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.after_all("rename", || SystemDisk.move_to(from, to))
    }

    fn remove(&self, path: &Path) -> io::Result<()> {
        self.after_all("remove", || SystemDisk.remove(path))
    }

    fn make_folder(&self, path: &Path) -> io::Result<()> {
        self.calls
            .timed("make folder", || SystemDisk.make_folder(path))
    }

    fn remove_folder(&self, path: &Path) -> io::Result<()> {
        self.after_all("remove folder", || SystemDisk.remove_folder(path))
    }

    fn flush_folder(&self, path: &Path) -> io::Result<()> {
        let is_copied = path
            .ancestors()
            .skip(1)
            .filter_map(Path::file_name)
            .any(|name| name == "restoring" || name == "backup");
        if is_copied {
            let mut waiting = self.waiting.lock().unwrap_or_else(PoisonError::into_inner);
            waiting.folders.push(path.to_owned());
            return Ok(());
        }
        self.flush_waiting()?;
        self.folder(path)
    }

    fn names(&self, path: &Path) -> io::Result<Vec<OsString>> {
        self.calls.timed("list folder", || SystemDisk.names(path))
    }

    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        self.calls
            .timed("open, read and close", || SystemDisk.read(path))
    }

    fn target(&self, path: &Path) -> io::Result<Option<PathBuf>> {
        SystemDisk.target(path)
    }

    fn look(&self, path: &Path) -> io::Result<Thing> {
        self.calls.timed("look", || SystemDisk.look(path))
    }
}

/// Runs one command and says how long it took, with its calls.
fn command(of: &str, threads: usize, act: impl FnOnce(Rounds) -> Outcome<()>) -> Outcome<()> {
    let calls = Arc::new(Calls::default());
    let disk = Rounds {
        threads,
        calls: calls.clone(),
        waiting: Mutex::default(),
    };
    let begun = Instant::now();
    act(disk)?;
    println!("total|{of}|{:.3}", begun.elapsed().as_secs_f64());
    calls.print(of);
    Ok(())
}

fn commands(work: &Path, run: usize, threads: usize) -> Outcome<()> {
    let (storage, source, restored) = (
        work.join("storage"),
        work.join("backup"),
        work.join("restored"),
    );
    let key = key()?;
    command(&format!("backup|{run}|{threads}"), threads, |disk| {
        let order = BackupOrder {
            storage,
            key: &key,
            destination: source.clone(),
            damage: Damage::Stops,
        };
        let made = back_up(&order, outside(disk)?);
        made.map(drop)
            .map_err(|failure| format!("{failure:?}").into())
    })?;
    command(&format!("restore|{run}|{threads}"), threads, |disk| {
        let order = RestoreOrder {
            source: source.clone(),
            key: &key,
            place: Place::Storage {
                path: restored.clone(),
                kept: Kept::Prevents,
            },
        };
        let done = restore(&order, outside(disk)?);
        done.map(drop)
            .map_err(|failure| format!("{failure:?}").into())
    })?;
    fs::remove_dir_all(source)?;
    Ok(fs::remove_dir_all(restored)?)
}

#[cfg(unix)]
fn open_folder(path: &Path) -> io::Result<File> {
    File::open(path)
}

#[cfg(windows)]
fn open_folder(path: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    /// `FILE_FLAG_BACKUP_SEMANTICS`, as the storage does.
    const FOLDERS_TOO: u32 = 0x0200_0000;
    OpenOptions::new()
        .write(true)
        .custom_flags(FOLDERS_TOO)
        .open(path)
}

/// The same calls one by one, with a folder for each file, so that opening, flushing and closing are told apart.
fn apart(work: &Path, run: usize, threads: usize) -> Outcome<()> {
    let (place, calls) = (work.join("apart"), Calls::default());
    fs::create_dir(&place)?;
    let paths: Vec<PathBuf> = (0..FILES_APART)
        .map(|number| place.join(number.to_string()))
        .collect();
    let content = vec![b'a'; BYTES_APART];
    let begun = Instant::now();
    for round in paths.chunks(IN_A_ROUND) {
        let mut files = Vec::new();
        for folder in round {
            calls.timed("make folder", || fs::create_dir(folder))?;
            let path = folder.join("file");
            let mut file = calls.timed("create", || {
                OpenOptions::new().write(true).create_new(true).open(&path)
            })?;
            calls.timed("write", || file.write_all(&content))?;
            files.push(file);
        }
        at_once(threads, files, |file| {
            calls.timed("flush file", || file.sync_all())?;
            calls.timed("close file", || drop(file));
            Ok(())
        })?;
    }
    at_once(threads, paths.clone(), |folder| {
        let opened = calls.timed("open folder", || open_folder(&folder))?;
        calls.timed("flush folder", || opened.sync_all())?;
        calls.timed("close folder", || drop(opened));
        Ok(())
    })?;
    for folder in &paths {
        let path = folder.join("file");
        calls.timed("look at file", || fs::symlink_metadata(&path))?;
        let opened = calls.timed("open file", || File::open(&path))?;
        calls.timed("close file only read", || drop(opened));
    }
    let of = format!("apart|{run}|{threads}");
    println!("total|{of}|{:.3}", begun.elapsed().as_secs_f64());
    calls.print(&of);
    Ok(fs::remove_dir_all(place)?)
}

fn main() -> Outcome<()> {
    let arguments = std::env::args().skip(1).filter(|one| one != "--bench");
    let arguments: Vec<String> = arguments.collect();
    if arguments.is_empty() {
        return Ok(());
    }
    let [objects, folders @ ..] = arguments.as_slice() else {
        return Err("give how many objects and a folder of each disk, that does not exist".into());
    };
    println!("total|what|run|threads|seconds");
    println!("call|what|run|threads|name|count|seconds|median us|95 % us");
    let begun = Instant::now();
    for folder in folders {
        println!(
            "disk|{folder}|after {:.0} seconds",
            begun.elapsed().as_secs_f64()
        );
        on_a_disk(Path::new(folder), objects.parse()?, begun)?;
    }
    println!("all of it: {:.0} seconds", begun.elapsed().as_secs_f64());
    Ok(())
}

fn on_a_disk(work: &Path, objects: usize, begun: Instant) -> Outcome<()> {
    fs::create_dir(work)?;
    let kept = write(&work.join("storage"), objects)?;
    println!("{} objects, {} bytes", kept.objects, kept.bytes);
    // Run 0 is thrown away: it pays for what was written without flushing.
    commands(work, 0, 1)?;
    for (place, threads) in ORDER.into_iter().enumerate() {
        let run = (place / 4).saturating_add(1);
        if begun.elapsed() > LAST_BEGINNING {
            println!("not done for lack of time: run {run} with {threads} threads");
            continue;
        }
        commands(work, run, threads)?;
        apart(work, run, threads)?;
    }
    Ok(fs::remove_dir_all(work)?)
}
