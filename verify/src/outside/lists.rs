//! The list of heads of each seal, rebuilt from the files of the outside place.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use serde_json::{Value, json};

use super::Outside;
use super::copy::{Copy, List};
use crate::canonical;
use crate::hash::Hash;
use crate::record::{Line, Seal};

/// Each line by its kind and its identifier.
type Lines = BTreeMap<(String, String), Line>;

/// A list with the hash that its seal has to say.
struct Rebuilt {
    lines: Lines,
    hash: Option<Hash>,
}

pub(super) struct Lists {
    rebuilt: BTreeMap<Hash, Rc<Rebuilt>>,
    /// The seals with a file whose list could not be rebuilt.
    wrong: BTreeSet<Hash>,
    /// The paths of the files that are accused of it: another copy of the same seal may be good.
    accused: BTreeSet<String>,
}

/// Why the list of a seal is not known.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Wrong {
    Here,
    /// An earlier file has said it: this one is not accused.
    Before,
}

impl Lists {
    /// In the order of the files, also of a seal that has another fault, so that one file does not accuse the next.
    pub(super) fn read(outside: &Outside) -> Self {
        let mut lists = Self {
            rebuilt: BTreeMap::new(),
            wrong: BTreeSet::new(),
            accused: BTreeSet::new(),
        };
        for (file, copy) in outside.copies() {
            match lists.rebuild(copy) {
                Ok(Some(list)) => {
                    lists.rebuilt.insert(copy.seal.hash, list);
                }
                Ok(None) => {}
                Err(wrong) => {
                    lists.wrong.insert(copy.seal.hash);
                    if wrong == Wrong::Here {
                        lists.accused.insert(file.path.clone());
                    }
                }
            }
        }
        lists
    }

    /// Whether something is wrong in the list of this file, and no file before has said it.
    pub(super) fn accuses(&self, path: &str) -> bool {
        self.accused.contains(path)
    }

    /// The records of the chains that a seal names, those of its list and those of its living replicas.
    pub(super) fn records(&self, seal: &Seal) -> u64 {
        let list = self.rebuilt.get(&seal.hash);
        let ended = list.into_iter().flat_map(|list| list.lines.values());
        let ended = ended.filter(|line| line.kind == "audit");
        let records = ended
            .chain(&seal.living)
            .map(|line| line.n.saturating_sub(line.first).saturating_add(1));
        records.fold(0, u64::saturating_add)
    }

    /// Nothing, if the file says that there is no list.
    fn rebuild(&self, copy: &Copy) -> Result<Option<Rc<Rebuilt>>, Wrong> {
        let before = copy.seal.before;
        let was = before.and_then(|before| self.rebuilt.get(&before));
        let unchanged = copy.lines.is_empty() && copy.left.is_empty();
        let list = match (copy.list, was) {
            (List::None, _) if unchanged => return Ok(None),
            (List::None, _) => return Err(Wrong::Here),
            (List::Changes, None) => {
                let said = before.is_some_and(|before| self.wrong.contains(&before));
                return Err(if said { Wrong::Before } else { Wrong::Here });
            }
            (List::Changes, Some(was)) if unchanged => Rc::clone(was),
            (List::Changes, Some(was)) => {
                Rc::new(changed(was.lines.clone(), Some(was), copy).ok_or(Wrong::Here)?)
            }
            (List::Whole, was) => {
                Rc::new(changed(Lines::new(), was.map(Rc::as_ref), copy).ok_or(Wrong::Here)?)
            }
        };
        if list.hash == Some(copy.seal.heads) {
            Ok(Some(list))
        } else {
            Err(Wrong::Here)
        }
    }
}

/// The list with what the file brings and takes away. Nothing, if one is there twice, if a line that left is not
/// the one that there was, or if one is missing without saying it.
fn changed(mut lines: Lines, was: Option<&Rebuilt>, copy: &Copy) -> Option<Rebuilt> {
    let mut left = BTreeSet::new();
    for line in &copy.left {
        let key = key(line);
        if was.is_some_and(|was| was.lines.get(&key) != Some(line)) {
            return None;
        }
        lines.remove(&key);
        if !left.insert(key) {
            return None;
        }
    }
    let mut brought = BTreeSet::new();
    for line in &copy.lines {
        if !brought.insert(key(line)) {
            return None;
        }
        lines.insert(key(line), line.clone());
    }
    let mut before = was.into_iter().flat_map(|was| was.lines.keys());
    let stays = |key: &(String, String)| lines.contains_key(key) || left.contains(key);
    if !before.all(stays) {
        return None;
    }
    let hash = hash_of(&lines);
    Some(Rebuilt { lines, hash })
}

fn key(line: &Line) -> (String, String) {
    (line.kind.clone(), line.id.clone())
}

/// That of the index of heads: each part by the first two digits of the SHA-256 of kind, a byte 0 and identifier, and in
/// each part the lines by kind and identifier (FMT-4.3).
fn hash_of(lines: &Lines) -> Option<Hash> {
    let mut parts: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    for ((kind, id), line) in lines {
        let digits = Hash::of_bytes(format!("{kind}\0{id}").as_bytes()).to_string();
        let part = digits.get(..2)?.to_owned();
        parts.entry(part).or_default().push(line.document());
    }
    let mut index = Vec::new();
    for (part, lines) in parts {
        let heads = json!({
            "contract": "nucifraga.heads",
            "contract_version": "1.0.0",
            "part": part,
            "lines": lines,
        });
        let blob = [b"\n".as_slice(), &canonical::write(&heads)].concat();
        index.push(json!({
            "part": part,
            "hash": Hash::of_document(&heads)?.to_string(),
            "blob": Hash::of_bytes(&blob).to_string(),
        }));
    }
    Hash::of_document(&json!({
        "contract": "nucifraga.heads_index",
        "contract_version": "1.0.0",
        "parts": index,
    }))
}
