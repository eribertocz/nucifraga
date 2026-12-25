//! A backup made on one platform is restored on the others (DLV-10.3 of `ornis`), with the commands of the product: this bench
//! only invents the storage, and at the end reads all that it keeps. Only the CI names it:
//!
//! - `make <folder> <own> <program>` invents a storage and leaves in `<folder>` the backup that the program makes of it and,
//!   apart from it, the invented installation key. In `<own>` it leaves the program and this bench, so that whoever restores
//!   compiles nothing.
//! - `restore <folder> <count>` restores each one of so many of those folders, with the program that is beside this bench.

/// What is written is in the folder of the other bench.
mod load {
    pub(crate) mod state;
}

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use load::state::{self, KEY, STREAMS, outside, settings, stream};
use nucifraga_contracts::Hash;
use nucifraga_ports::{Content, Known, Store, StreamName};
use nucifraga_store::{Directory, SystemDisk};

type Outcome<T> = Result<T, Box<dyn Error>>;

/// Enough to have of everything.
const OBJECTS: usize = 100;
const BACKUP: &str = "backup";
const KEY_FILE: &str = "storage.key";
const PROGRAM: &str = "nucifraga";
const CONFIGURATION: &str = "nucifraga.toml";

fn main() -> Outcome<()> {
    let arguments = std::env::args().skip(1).filter(|one| one != "--bench");
    let arguments: Vec<String> = arguments.collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match arguments.as_slice() {
        [] => Ok(()),
        ["make", folder, own, program] => {
            let program = named(Path::new(program));
            make(Path::new(folder), Path::new(own), &program)
        }
        ["restore", folder, count] => restore_all(Path::new(folder), count.parse()?),
        _ => Err("give `make <folder> <own> <program>`, or `restore <folder> <count>`".into()),
    }
}

/// With what the system adds to the name of a program.
fn named(program: &Path) -> PathBuf {
    program.with_extension(std::env::consts::EXE_EXTENSION)
}

fn make(folder: &Path, own: &Path, program: &Path) -> Outcome<()> {
    let work = temporary("made")?;
    let kept = state::write(&work.join("storage"), OBJECTS)?;
    println!("{} objects, {} bytes", kept.objects, kept.bytes);
    fs::create_dir_all(folder)?;
    let key = std::path::absolute(folder)?.join(KEY_FILE);
    fs::write(&key, KEY.repeat(32))?;
    configure(&work, &key)?;
    let backup = std::path::absolute(folder)?.join(BACKUP);
    run(program, &work, "backup", &backup)?;
    fs::create_dir_all(own)?;
    fs::copy(program, named(&own.join(PROGRAM)))?;
    fs::copy(std::env::current_exe()?, named(&own.join("travel")))?;
    Ok(fs::remove_dir_all(work)?)
}

/// Writes a configuration with its storage in this folder. All that it names is invented.
fn configure(work: &Path, key: &Path) -> Outcome<()> {
    let [audit, secret] = ["audit.key", "oidc.secret"].map(|name| work.join(name));
    fs::write(&audit, KEY.repeat(32))?;
    fs::write(&secret, "invented")?;
    let (storage, key) = (work.join("storage"), std::path::absolute(key)?);
    let [storage, key, audit, secret] =
        [storage, key, audit, secret].map(|path| path.to_string_lossy().into_owned());
    let configuration = format!(
        "[server]
address = \"https://nucifraga.example.com\"
[storage]
path = '{storage}'
key = {{ file = '{key}' }}
[audit]
signing_key = {{ file = '{audit}' }}
[[identity.issuers]]
id = \"company\"
issuer = \"https://id.example.com\"
client_id = \"nucifraga-read\"
client_secret = {{ file = '{secret}' }}
"
    );
    Ok(fs::write(work.join(CONFIGURATION), configuration)?)
}

/// Runs an order of the program over a folder, as a person writes it.
fn run(program: &Path, work: &Path, order: &str, folder: &Path) -> Outcome<()> {
    let mut command = Command::new(std::path::absolute(program)?);
    command.arg(order).arg(folder);
    if order != "verify-backup" {
        command.arg("--config").arg(work.join(CONFIGURATION));
    }
    let status = command.status()?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("`nucifraga {order}` ended with {status}").into())
    }
}

fn restore_all(folder: &Path, count: usize) -> Outcome<()> {
    let program = named(&std::env::current_exe()?.with_file_name(PROGRAM));
    let mut restored: usize = 0;
    for entry in fs::read_dir(folder)? {
        let made = entry?.path();
        restore_one(&program, &made).map_err(|failure| format!("{}: {failure}", made.display()))?;
        println!("{} is restored here, and opens", made.display());
        restored = restored.saturating_add(1);
    }
    if restored == count {
        Ok(())
    } else {
        Err(format!("there are {restored} backups, and not {count}").into())
    }
}

fn restore_one(program: &Path, made: &Path) -> Outcome<()> {
    let work = temporary("restored")?;
    configure(&work, &made.join(KEY_FILE))?;
    let backup = std::path::absolute(made.join(BACKUP))?;
    run(program, &work, "verify-backup", &backup)?;
    run(program, &work, "restore", &backup)?;
    let storage = work.join("storage");
    let opened = Directory::open(settings(&storage)?, outside(SystemDisk)?);
    let opened = opened.map_err(|failure| format!("{failure:?}"))?;
    if let Some(closed) = opened.closed.first() {
        return Err(format!("it stays closed: {closed:?}").into());
    }
    for talk in 0..OBJECTS / state::OBJECTS_OF_A_TALK {
        for number in 0..STREAMS {
            let stream = stream(talk, number)?;
            opens(&opened.directory, &storage, &stream, number == 0)?;
        }
    }
    drop(opened);
    Ok(fs::remove_dir_all(work)?)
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

/// A new folder.
fn temporary(name: &str) -> Outcome<PathBuf> {
    let name = format!("nucifraga-travel-{name}-{}", std::process::id());
    let folder = std::env::temp_dir().join(name);
    fs::create_dir(&folder)?;
    Ok(folder)
}
