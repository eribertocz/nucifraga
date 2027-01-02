//! The document that says what a backup has, `nucifraga.backup` (STO-4.1). It may name a million files, so it is never held
//! whole as a tree: only its frame, that is, the document with its first two files, goes through one. The rest are put in
//! the frame, or taken from it, one by one.

use std::collections::{BTreeMap, BTreeSet};

use nucifraga_contracts::types::backup_1::{Backup, BackupFile, BackupLayout};
use nucifraga_contracts::{DistinctList, Json, List, Shape, Text, UtcInstant, form};
use nucifraga_ports::StreamName;

use crate::begin::InstallationId;
use crate::copy::Written;
use crate::layout;

/// What goes before the files. Between quotes, a text has it with a `\`.
const BEFORE_FILES: &[u8] = br#""files":["#;

/// How many files the frame has: the fewest that the contract admits.
const OF_FRAME: usize = 2;

/// How it names what was damaged.
pub(crate) type ItsPath = Text<form::ObjectPath, 0, 300>;

/// What it says.
pub(crate) struct Contents<'a> {
    /// When the backup was begun.
    pub(crate) at: &'a UtcInstant,
    pub(crate) written: &'a BTreeMap<String, Written>,
    /// Without it there is no document.
    pub(crate) installation: Option<&'a InstallationId>,
    pub(crate) damaged: BTreeSet<ItsPath>,
    pub(crate) left_out: &'a BTreeSet<StreamName>,
}

impl Contents<'_> {
    /// Its canonical bytes. Nothing, if the contract does not admit it.
    pub(crate) fn canonical(self) -> Option<Vec<u8>> {
        let mut files = self.written.iter().map(|(path, written)| {
            Some(BackupFile {
                path: Text::as_it_came(path.clone()).ok()?,
                sha256: written.hash.clone(),
                size: written.size,
            })
        });
        let first: Vec<BackupFile> = files.by_ref().take(OF_FRAME).collect::<Option<_>>()?;
        let of_first = joined(&first);
        let frame = self.frame(first)?;
        let is_admitted = admits(&frame.files, self.written.len());
        let frame = frame.to_json().canonical();
        let end = start_of_files(&frame).and_then(|start| start.checked_add(of_first.len()));
        let (before, after) = end.and_then(|end| frame.split_at_checked(end))?;
        let mut bytes = before.to_vec();
        for file in files {
            bytes.push(b',');
            bytes.extend(file?.to_json().canonical());
        }
        bytes.extend(after);
        is_admitted.then_some(bytes)
    }

    fn frame(&self, files: Vec<BackupFile>) -> Option<Backup> {
        let left_out = self.left_out.iter().map(layout::stream);
        let left_out = left_out.map(Text::as_it_came).collect::<Result<_, _>>();
        let (
            Ok(files),
            Ok(left_out),
            Ok(damaged),
            Ok(contract_version),
            Ok(made_by),
            Some(installation),
        ) = (
            List::new(files),
            left_out.and_then(DistinctList::new),
            DistinctList::new(self.damaged.iter().cloned().collect()),
            Text::ours("1.0.0"),
            Text::ours(env!("CARGO_PKG_VERSION")),
            self.installation.cloned(),
        )
        else {
            return None;
        };
        Some(Backup {
            at: self.at.clone(),
            contract_version,
            damaged,
            files,
            installation,
            layout: BackupLayout::Nucifraga1,
            left_out,
            made_by,
            seal: None,
        })
    }
}

/// The index that has these bytes. Nothing, if they are not the canonical ones of a document that the contract admits, with
/// its files in the order of their paths.
pub(crate) fn read(bytes: &[u8]) -> Option<Backup> {
    let start = start_of_files(bytes);
    let (before, mut rest) = start.and_then(|start| bytes.split_at_checked(start))?;
    let mut files: Vec<BackupFile> = Vec::new();
    let after = loop {
        let (file, next) = first_file(rest)?;
        if files.last().is_some_and(|last| last.path >= file.path) {
            return None;
        }
        files.push(file);
        match next.split_first()? {
            (b',', next) => rest = next,
            _ => break next,
        }
    };
    let first = files.get(..OF_FRAME)?;
    let frame = [before, &joined(first), after].concat();
    let index = Backup::from_json(Json::read(&frame).ok()?).ok()?;
    if index.to_json().canonical() != frame {
        return None;
    }
    let files = List::new(files).ok();
    files.map(|files| Backup { files, ..index })
}

/// Whether the contract admits so many items in a list of this kind.
pub(crate) fn admits<T, const LEAST: usize, const MOST: usize>(
    _: &List<T, LEAST, MOST>,
    count: usize,
) -> bool {
    (LEAST..=MOST).contains(&count)
}

fn start_of_files(bytes: &[u8]) -> Option<usize> {
    let mut places = bytes.windows(BEFORE_FILES.len());
    let place = places.position(|here| here == BEFORE_FILES)?;
    place.checked_add(BEFORE_FILES.len())
}

/// The file with which these bytes begin, and what follows it. No path has a `}`.
fn first_file(bytes: &[u8]) -> Option<(BackupFile, &[u8])> {
    let end = bytes.iter().position(|byte| *byte == b'}')?;
    let after = end.checked_add(1);
    let (written, next) = after.and_then(|after| bytes.split_at_checked(after))?;
    let file = BackupFile::from_json(Json::read(written).ok()?).ok()?;
    (file.to_json().canonical() == written).then_some((file, next))
}

/// As they are one after another in the list.
fn joined(files: &[BackupFile]) -> Vec<u8> {
    let files: Vec<_> = files
        .iter()
        .map(|file| file.to_json().canonical())
        .collect();
    files.join(&b',')
}
