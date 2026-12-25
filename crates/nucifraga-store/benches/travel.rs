//! A backup made on one platform is restored on the others (DLV-10.3 of `ornis`). Only the CI names it:
//!
//! - `make <folder>` leaves there a backup of an invented storage, apart from it the invented installation key, and this same
//!   program, so that whoever restores compiles nothing.
//! - `restore <folder> <count>` restores each one of so many of those folders, and reads all that they keep.

/// What is written is in the folder of the other bench.
mod load {
    pub(crate) mod measure;
    pub(crate) mod state;
}

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use load::state::{self, KEY, STREAMS, key, outside, settings, stream};
use nucifraga_contracts::Hash;
use nucifraga_ports::{Content, Known, Store, StreamName};
use nucifraga_store::{
    BackupOrder, Damage, Directory, InstallationKey, Place, RestoreOrder, SystemDisk, back_up,
    restore,
};

type Outcome<T> = Result<T, Box<dyn Error>>;

/// Enough to have of everything.
const OBJECTS: usize = 100;
const BACKUP: &str = "backup";
const KEY_FILE: &str = "storage.key";

fn main() -> Outcome<()> {
    let arguments = std::env::args().skip(1).filter(|one| one != "--bench");
    let arguments: Vec<String> = arguments.collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match arguments.as_slice() {
        [] => Ok(()),
        ["make", folder] => make(Path::new(folder)),
        ["restore", folder, count] => restore_all(Path::new(folder), count.parse()?),
        _ => Err("give `make <folder>`, or `restore <folder> <count>`".into()),
    }
}

fn make(folder: &Path) -> Outcome<()> {
    // Once, for the estimate of OPS-3.2 on each system. The next commit takes it away.
    load::measure::measure(&temporary("measured"), 10_000)?;
    let storage = temporary("made");
    let kept = state::write(&storage, OBJECTS)?;
    println!("{} objects, {} bytes", kept.objects, kept.bytes);
    fs::create_dir_all(folder)?;
    let order = BackupOrder {
        storage: storage.clone(),
        key: &key()?,
        destination: std::path::absolute(folder)?.join(BACKUP),
        damage: Damage::Stops,
    };
    let made = back_up(&order, outside(SystemDisk)?);
    println!("{:?}", made.map_err(|failure| format!("{failure:?}"))?);
    fs::write(folder.join(KEY_FILE), KEY.repeat(32))?;
    let program = std::env::current_exe()?;
    fs::copy(
        program,
        folder.join(format!("travel{}", std::env::consts::EXE_SUFFIX)),
    )?;
    Ok(fs::remove_dir_all(storage)?)
}

fn restore_all(folder: &Path, count: usize) -> Outcome<()> {
    let mut restored: usize = 0;
    for entry in fs::read_dir(folder)? {
        let made = entry?.path();
        restore_one(&made).map_err(|failure| format!("{}: {failure}", made.display()))?;
        println!("{} is restored here, and opens", made.display());
        restored = restored.saturating_add(1);
    }
    if restored == count {
        Ok(())
    } else {
        Err(format!("there are {restored} backups, and not {count}").into())
    }
}

fn restore_one(made: &Path) -> Outcome<()> {
    let key = InstallationKey::of_file(&fs::read(made.join(KEY_FILE))?);
    let directory = temporary("restored");
    let order = RestoreOrder {
        source: made.join(BACKUP),
        key: &key.ok_or("it is not a key")?,
        place: Place::Apart(directory.clone()),
    };
    let restored = restore(&order, outside(SystemDisk)?);
    restored.map_err(|failure| format!("{failure:?}"))?;
    let opened = Directory::open(settings(&directory)?, outside(SystemDisk)?);
    let opened = opened.map_err(|failure| format!("{failure:?}"))?;
    if let Some(closed) = opened.closed.first() {
        return Err(format!("it stays closed: {closed:?}").into());
    }
    for talk in 0..OBJECTS / state::OBJECTS_OF_A_TALK {
        for number in 0..STREAMS {
            opens(
                &opened.directory,
                &directory,
                &stream(talk, number)?,
                number == 0,
            )?;
        }
    }
    drop(opened);
    Ok(fs::remove_dir_all(directory)?)
}

/// Reads a stream and its blobs. The first one of each talk has two batches and two blobs, and the others one batch.
fn opens(store: &Directory, folder: &Path, stream: &StreamName, is_first: bool) -> Outcome<()> {
    let events = store.read(stream, Known::Nothing);
    let events = events.map_err(|failure| format!("{failure:?}"))?;
    let are_open = events
        .iter()
        .all(|event| matches!(event.body, Content::Readable(_)));
    let blobs = folder.join("blobs/mission").join(stream.id.as_str());
    let mut open_blobs: usize = 0;
    if is_first {
        for entry in fs::read_dir(blobs)? {
            let name = entry?.file_name().to_string_lossy().into_owned();
            let name = Hash::as_it_came(name).map_err(|refusal| format!("{refusal:?}"))?;
            let blob = store.blob(stream, &name);
            match blob.map_err(|failure| format!("{failure:?}"))? {
                Some(Content::Readable(content)) if content.len() == state::BYTES_OF_BLOB => {
                    open_blobs = open_blobs.saturating_add(1);
                }
                other => return Err(format!("{other:?}").into()),
            }
        }
    }
    let expected = if is_first { (2, 2) } else { (1, 0) };
    if are_open && (events.len(), open_blobs) == expected {
        Ok(())
    } else {
        Err(format!(
            "a stream has {} events and {open_blobs} blobs",
            events.len()
        )
        .into())
    }
}

fn temporary(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("nucifraga-travel-{name}-{}", std::process::id()))
}
