//! The seals of the storage and of the outside place together, each one by its hash: who names whom, and which ones are
//! believed (the first part of FMT-4.11).

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use crate::fault::{Fault, Form};
use crate::hash::Hash;
use crate::record::{Order, Seal};

pub(crate) struct Seals {
    all: BTreeMap<Hash, Rc<Seal>>,
    believed: BTreeSet<Hash>,
}

impl Seals {
    /// `accepted` has the `kid` of each key accepted from outside (AUD-2.5). Of two with the same hash, the last one stays.
    pub(crate) fn new(seals: impl Iterator<Item = Rc<Seal>>, accepted: &[String]) -> Self {
        let all: BTreeMap<Hash, Rc<Seal>> = seals.map(|seal| (seal.hash, seal)).collect();
        let believed = believed(&all, accepted);
        Self { all, believed }
    }

    pub(crate) fn get(&self, hash: Hash) -> Option<&Rc<Seal>> {
        self.all.get(&hash)
    }

    pub(crate) fn believes(&self, seal: &Seal) -> bool {
        self.believed.contains(&seal.hash)
    }

    /// The seal before this one, if it is anywhere.
    pub(crate) fn before(&self, seal: &Seal) -> Option<&Rc<Seal>> {
        self.get(seal.before?)
    }

    /// Those that some other one names.
    pub(crate) fn named(&self) -> BTreeSet<Hash> {
        self.all.values().flat_map(|seal| seal.names()).collect()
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
        for seal in self.all.values() {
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

    /// Whether both keys signed a change of key. If the seal before is nowhere, its signature cannot be tried, and it counts
    /// as one that did not sign.
    pub(crate) fn is_change_by_both(&self, seal: &Seal) -> bool {
        self.before(seal)
            .is_some_and(|before| seal.changes_key_of(before))
    }
}

/// It is signed with a key that nobody accepted.
pub(crate) fn key_of(seal: &Seal, path: &str) -> Fault {
    let (number, kid) = (seal.number, seal.kid.clone());
    Fault::new(path, Form::Key { number, kid })
}

/// Forwards from the accepted keys, and backwards from what is believed. What is believed only backwards believes nothing
/// forwards: a key that was replaced signs nothing new.
fn believed(all: &BTreeMap<Hash, Rc<Seal>>, accepted: &[String]) -> BTreeSet<Hash> {
    let signed: BTreeMap<Hash, &Seal> = all
        .iter()
        .filter(|(_, seal)| seal.is_signed())
        .map(|(hash, seal)| (*hash, seal.as_ref()))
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
