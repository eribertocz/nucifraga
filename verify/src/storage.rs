//! The parts of FMT-4.11 that look at a storage: its seals, the heads of the last one, and its chains.

mod chain;
mod heads;
mod seal_stream;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::rc::Rc;

use crate::disk::{self, Found, Refused};
use crate::fault::Fault;
use crate::hash::Hash;
use crate::record::{Line, Seal};
use crate::schema::Schemas;
use crate::seals::Seals;
use crate::words::file_name;
use chain::{Chain, Told};
pub(crate) use seal_stream::{SealStream, Sealed};

const CHAINS: &str = "streams/audit";

/// What the chains say when nothing is wrong.
#[derive(Default)]
pub(crate) struct Records {
    /// How many there are, and how many of them no seal covers yet.
    pub(crate) count: u64,
    pub(crate) unsealed: u64,
    /// The instant of the first one.
    pub(crate) first: Option<String>,
    /// Whether the beginning of some chain is no longer there.
    pub(crate) expired: bool,
}

/// What the last seal says of the chains.
pub(crate) struct Ends {
    /// By the name of each chain, with whether it had ended.
    chains: BTreeMap<String, (Line, bool)>,
    /// Whether every chain that it names is known: then, one that is not here begins with its event 1.
    whole: bool,
}

/// The third and the fourth part, with the first thing broken of the heads and of each chain.
pub(crate) fn check_chains(
    storage: &Path,
    last: Option<&Rc<Seal>>,
    seals: &Seals,
    installation: &str,
    schemas: &Schemas,
) -> Result<(Vec<Fault>, Records), Refused> {
    let mut faults = Vec::new();
    let (ends, fault) = Ends::of_last(storage, last, seals, schemas)?;
    faults.extend(fault);
    let mut records = Records::default();
    let Some(folders) = folders(storage, &ends)? else {
        faults.push(Fault::altered(CHAINS));
        return Ok((faults, records));
    };
    let named = ends.chains.keys().cloned();
    let names: BTreeSet<String> = folders.keys().cloned().chain(named).collect();
    for name in names {
        let path = format!("{CHAINS}/{name}");
        let items = match folders.get(&name) {
            Some(folder) => {
                let folder = Path::new(CHAINS).join(folder);
                crate::stream::read(storage, &folder, &path, schemas)?
            }
            None => Vec::new(),
        };
        let chain = Chain {
            name: &name,
            path: &path,
            installation,
            end: ends.chains.get(&name),
            whole: ends.whole,
            schemas,
        };
        match chain.check(&items) {
            Ok(Some(told)) => records.add(told),
            Ok(None) => {}
            Err(fault) => faults.push(fault),
        }
    }
    Ok((faults, records))
}

/// The folder of each chain, by the name with which it is said, also if what there is in its place is no folder. One that
/// is being deleted (FMT-3.4) is not there for anybody, unless the last seal names it. Nothing, if they cannot be listed.
fn folders(
    storage: &Path,
    ends: &Ends,
) -> Result<Option<BTreeMap<String, std::ffi::OsString>>, Refused> {
    let names = match disk::names(storage, Path::new(CHAINS))? {
        Found::Nothing => Vec::new(),
        Found::Unreadable => return Ok(None),
        Found::Whole(names) => names,
    };
    let mut folders = BTreeMap::new();
    for name in names {
        let said = file_name(&name);
        let gone = Path::new(CHAINS).join(&name).join("gone");
        let leaves = matches!(disk::file(storage, &gone)?, Found::Whole(_));
        if ends.chains.contains_key(&said) || !leaves {
            folders.insert(said, name);
        }
    }
    Ok(Some(folders))
}

impl Ends {
    /// With the first thing broken of the heads (the third part). A seal that is not believed says nothing. One that is
    /// believed by another copy does, although its signature is false here: the hash is of what it says.
    fn of_last(
        storage: &Path,
        last: Option<&Rc<Seal>>,
        seals: &Seals,
        schemas: &Schemas,
    ) -> Result<(Self, Option<Fault>), Refused> {
        Ok(match last {
            Some(last) if seals.knows(last.hash) => {
                let (lines, fault) = heads::read(storage, last, schemas)?;
                (Self::new(lines, &last.living, fault.is_none()), fault)
            }
            last => (Self::new(Vec::new(), &[], last.is_none()), None),
        })
    }

    fn new(lines: Vec<Line>, living: &[Line], whole: bool) -> Self {
        let ended = lines.into_iter().filter(|line| line.kind == "audit");
        let mut chains: BTreeMap<String, (Line, bool)> =
            ended.map(|line| (line.id.clone(), (line, true))).collect();
        for line in living {
            let ended = chains.contains_key(&line.id);
            chains.insert(line.id.clone(), (line.clone(), ended));
        }
        Self { chains, whole }
    }
}

impl Records {
    fn add(&mut self, told: Told) {
        self.count = self.count.saturating_add(told.count);
        self.unsealed = self.unsealed.saturating_add(told.unsealed);
        self.expired |= told.expired;
        self.first = [self.first.take(), Some(told.first)]
            .into_iter()
            .flatten()
            .min();
    }
}

/// The path of an event: its number has 12 digits.
fn place(path: &str, n: u64) -> String {
    format!("{path}/{n:012}")
}

/// The path of a blob of the seals.
fn blob(name: Hash) -> String {
    format!("blobs/seals/_/{name}")
}
