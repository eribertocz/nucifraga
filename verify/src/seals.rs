//! The seals of the storage and of the outside place together, each one by its hash: who names whom, and which ones are
//! believed (the first part of FMT-4.11).

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use crate::fault::{Fault, Form};
use crate::hash::Hash;
use crate::record::{Order, Seal, Signatures};

pub(crate) struct Seals {
    all: BTreeMap<Hash, Copies>,
    believed: BTreeSet<Hash>,
}

/// The copies of one seal: the same hash, and perhaps not the same signatures.
struct Copies {
    /// The one whose signatures are right, which counts for the others.
    best: Rc<Seal>,
    right: Right,
    others: BTreeMap<Signatures, Right>,
}

/// Whether its own key signed a copy, and whether the key that it changes did too.
#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
struct Right {
    own: bool,
    before: bool,
}

/// Who signed a change of key.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Change {
    Both,
    /// The old key did not sign it.
    OnlyNew,
    /// It has a signature of the old key, and the seal before, which has that key, is not there to try it.
    Unknown,
}

impl Seals {
    /// `accepted` has the `kid` of each key accepted from outside (AUD-2.5).
    pub(crate) fn new(seals: impl Iterator<Item = Rc<Seal>>, accepted: &[String]) -> Self {
        let mut copies: BTreeMap<Hash, BTreeMap<Signatures, Rc<Seal>>> = BTreeMap::new();
        for seal in seals {
            let same = copies.entry(seal.hash).or_default();
            same.insert(seal.signatures.clone(), seal);
        }
        let any = |hash: Hash| copies.get(&hash)?.values().next();
        let all = copies.iter().filter_map(|(hash, same)| {
            let others: BTreeMap<Signatures, Right> = same
                .iter()
                .map(|(signatures, seal)| {
                    // The key is in what the hash covers, so any copy of the one before has it.
                    let before = seal.before.and_then(any);
                    let right = Right {
                        own: seal.is_signed(),
                        before: before.is_some_and(|before| seal.changes_key_of(before)),
                    };
                    (signatures.clone(), right)
                })
                .collect();
            let (signatures, right) = others.iter().max_by_key(|(_, right)| **right)?;
            let best = Rc::clone(same.get(signatures)?);
            let right = *right;
            Some((
                *hash,
                Copies {
                    best,
                    right,
                    others,
                },
            ))
        });
        let all: BTreeMap<Hash, Copies> = all.collect();
        let believed = believed(&all, accepted);
        Self { all, believed }
    }

    pub(crate) fn get(&self, hash: Hash) -> Option<&Rc<Seal>> {
        self.all.get(&hash).map(|copies| &copies.best)
    }

    /// Whether the seal is believed, and this copy of it has the signature of its key.
    pub(crate) fn believes(&self, seal: &Seal) -> bool {
        self.knows(seal.hash)
            && self.all.get(&seal.hash).is_some_and(|copies| {
                let right = copies.others.get(&seal.signatures);
                right.is_some_and(|right| right.own)
            })
    }

    /// Whether the seal is believed, whatever each of its copies is worth.
    pub(crate) fn knows(&self, hash: Hash) -> bool {
        self.believed.contains(&hash)
    }

    /// The seal before this one, if it is anywhere.
    pub(crate) fn before(&self, seal: &Seal) -> Option<&Rc<Seal>> {
        self.get(seal.before?)
    }

    /// How many there are. Two copies are one seal.
    pub(crate) fn count(&self) -> usize {
        self.all.len()
    }

    /// Each one once.
    fn seals(&self) -> impl Iterator<Item = &Seal> {
        self.all.values().map(|copies| copies.best.as_ref())
    }

    /// Those that some other one names.
    pub(crate) fn named(&self) -> BTreeSet<Hash> {
        self.seals().flat_map(|seal| seal.names()).collect()
    }

    /// These, those that they name, and those that these reach.
    pub(crate) fn reached(&self, from: impl Iterator<Item = Hash>) -> BTreeSet<Hash> {
        let mut reached: BTreeSet<Hash> = from.collect();
        let mut waiting: Vec<Hash> = reached.iter().copied().collect();
        while let Some(seal) = waiting.pop().and_then(|hash| self.get(hash)) {
            for named in seal.names().filter(|hash| self.all.contains_key(hash)) {
                if reached.insert(named) {
                    waiting.push(named);
                }
            }
        }
        reached
    }

    /// This one and those that reach it.
    pub(crate) fn reaching(&self, hash: Hash) -> BTreeSet<Hash> {
        let mut who_names: BTreeMap<Hash, Vec<Hash>> = BTreeMap::new();
        for seal in self.seals() {
            for named in seal.names() {
                who_names.entry(named).or_default().push(seal.hash);
            }
        }
        let mut reaching = BTreeSet::from([hash]);
        let mut waiting = vec![hash];
        while let Some(named) = waiting.pop() {
            for one in who_names.get(&named).into_iter().flatten() {
                if reaching.insert(*one) {
                    waiting.push(*one);
                }
            }
        }
        reaching
    }

    /// The first thing broken of those that a seal says by itself and of the one before it (the second part).
    pub(crate) fn fault_of(&self, seal: &Seal, installation: &str, path: &str) -> Option<Fault> {
        if seal.installation != installation {
            return Some(Fault::altered(path));
        }
        if !self.believes(seal) {
            return Some(key_of(seal, path));
        }
        let before = self.before(seal);
        let number = before.map_or(0, |before| before.number);
        let outside = seal.outside().map_or(0, |end| end.number);
        if seal.has_order(Order::Nobody) {
            return Some(Fault::new(path, Form::Cut { number, outside }));
        }
        let kid = seal.kid_before.as_ref().unwrap_or(&seal.kid);
        let hides_change = before.is_some_and(|before| before.kid != *kid);
        let follows = number.max(outside).checked_add(1) == Some(seal.number);
        let knows_before = before.is_some() || seal.before.is_none();
        (hides_change || knows_before && !follows).then(|| Fault::altered(path))
    }

    /// Who signed the change of key that a seal says, by the copy that counts.
    pub(crate) fn change(&self, seal: &Seal) -> Change {
        let seal = self.get(seal.hash).map_or(seal, Rc::as_ref);
        match self.before(seal) {
            Some(before) if seal.changes_key_of(before) => Change::Both,
            None if seal.has_signature_of_before() => Change::Unknown,
            Some(_) | None => Change::OnlyNew,
        }
    }
}

/// It is signed with a key that nobody accepted.
pub(crate) fn key_of(seal: &Seal, path: &str) -> Fault {
    let (number, kid) = (seal.number, seal.kid.clone());
    Fault::new(path, Form::Key { number, kid })
}

/// Forwards from the accepted keys, and backwards from what is believed. What is believed only backwards believes nothing
/// forwards: a key that was replaced signs nothing new.
fn believed(all: &BTreeMap<Hash, Copies>, accepted: &[String]) -> BTreeSet<Hash> {
    let signed: BTreeMap<Hash, &Seal> = all
        .iter()
        .filter(|(_, copies)| copies.right.own)
        .map(|(hash, copies)| (*hash, copies.best.as_ref()))
        .collect();
    let mut who_names: BTreeMap<Hash, Vec<&Seal>> = BTreeMap::new();
    for seal in signed.values() {
        for named in seal.names() {
            who_names.entry(named).or_default().push(seal);
        }
    }
    let passes = |seal: &Seal, named: &Seal| seal.kid == named.kid || seal.changes_key_of(named);

    let accepted = signed.values().filter(|seal| accepted.contains(&seal.kid));
    let mut believed: BTreeSet<Hash> = accepted.map(|seal| seal.hash).collect();
    let mut waiting: Vec<Hash> = believed.iter().copied().collect();
    while let Some(named) = waiting.pop().and_then(|hash| signed.get(&hash)) {
        for seal in who_names.get(&named.hash).into_iter().flatten() {
            if !believed.contains(&seal.hash) && passes(seal, named) {
                believed.insert(seal.hash);
                waiting.push(seal.hash);
            }
        }
    }

    let mut waiting: Vec<Hash> = believed.iter().copied().collect();
    while let Some(seal) = waiting.pop().and_then(|hash| signed.get(&hash)) {
        for named in seal.names().filter_map(|hash| signed.get(&hash)) {
            if !believed.contains(&named.hash) && (seal.restore.is_some() || passes(seal, named)) {
                believed.insert(named.hash);
                waiting.push(named.hash);
            }
        }
    }
    believed
}
