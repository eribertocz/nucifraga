//! The document that says what a backup has, `nucifraga.backup` (STO-4.1).

use std::collections::{BTreeMap, BTreeSet};

use nucifraga_contracts::types::backup_1::{Backup, BackupFile};
use nucifraga_contracts::{DistinctList, List, Text, UtcInstant, form};
use nucifraga_ports::StreamName;

use crate::begin::InstallationId;
use crate::copy::Written;
use crate::layout;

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
    /// Nothing, if the contract does not admit it.
    pub(crate) fn document(self) -> Option<Backup> {
        let files = self.written.iter().map(|(path, written)| {
            Text::as_it_came(path.clone()).map(|path| BackupFile {
                path,
                sha256: written.hash.clone(),
                size: written.size,
            })
        });
        let files = files.collect::<Result<_, _>>().and_then(List::new);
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
            files,
            left_out.and_then(DistinctList::new),
            DistinctList::new(self.damaged.into_iter().collect()),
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
            left_out,
            made_by,
            seal: None,
        })
    }
}
