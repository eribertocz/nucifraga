//! The document that says what a backup has, `nucifraga.backup` (STO-4.1).

use std::collections::{BTreeMap, BTreeSet};

use nucifraga_contracts::types::backup_1::{Backup, BackupFile};
use nucifraga_contracts::{DistinctList, List, Refusal, Text, UtcInstant, form};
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
    /// # Errors
    ///
    /// The contract does not admit it.
    pub(crate) fn document(self) -> Result<Backup, Refusal> {
        let files = self.written.iter().map(|(path, written)| {
            Ok(BackupFile {
                path: Text::as_it_came(path.clone())?,
                sha256: written.hash.clone(),
                size: written.size,
            })
        });
        let left_out = self.left_out.iter().map(layout::stream);
        let left_out = left_out.map(Text::as_it_came);
        Ok(Backup {
            at: self.at.clone(),
            contract_version: Text::ours("1.0.0")?,
            damaged: DistinctList::new(self.damaged.into_iter().collect())?,
            files: List::new(files.collect::<Result<_, _>>()?)?,
            installation: self.installation.cloned().ok_or(Refusal::NotJson)?,
            left_out: DistinctList::new(left_out.collect::<Result<_, _>>()?)?,
            made_by: Text::ours(env!("CARGO_PKG_VERSION"))?,
            seal: None,
        })
    }
}
