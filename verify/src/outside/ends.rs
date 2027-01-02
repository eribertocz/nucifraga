//! Which seal is the last one, and which seals outside it does not reach.

use std::collections::BTreeSet;
use std::rc::Rc;

use super::Outside;
use crate::hash::Hash;
use crate::record::Seal;
use crate::seals::Seals;
use crate::storage::Sealed;

pub(super) struct Ends {
    pub(super) last: Option<Rc<Seal>>,
    /// Those that were cut from the storage.
    pub(super) cut: BTreeSet<Hash>,
    /// Those that the last restore could not see, which are not joined yet.
    pub(super) unjoined: BTreeSet<Hash>,
}

impl Ends {
    /// `there` has the seals of the outside place.
    pub(super) fn of_storage(seals: &Seals, there: &BTreeSet<Hash>, stored: &[&Sealed]) -> Self {
        let last = stored.last().map(|one| Rc::clone(&one.seal));
        let reached = seals.reached(stored.iter().map(|one| one.seal.hash));
        Self::with(seals, there, &reached, last)
    }

    /// Any of the ends may be the one that is in use. The one that leaves fewest seals cut is taken; if equal, fewest not
    /// joined; and if equal, the last by the name of its file.
    pub(super) fn of_outside(seals: &Seals, there: &BTreeSet<Hash>, outside: &Outside) -> Self {
        let named = seals.named();
        let ends = outside.seals().filter(|seal| !named.contains(&seal.hash));
        let mut best: Option<Self> = None;
        for end in ends {
            let reached = seals.reached([end.hash].into_iter());
            let one = Self::with(seals, there, &reached, Some(Rc::clone(end)));
            // They come by the name of their file, so of two that are equal the later one is taken. Only the best one is
            // kept: whoever writes in the place may put as many ends there as they want.
            if best.as_ref().is_none_or(|best| one.left() <= best.left()) {
                best = Some(one);
            }
        }
        best.unwrap_or(Self {
            last: None,
            cut: BTreeSet::new(),
            unjoined: BTreeSet::new(),
        })
    }

    /// How many it leaves cut, and how many not joined.
    fn left(&self) -> (usize, usize) {
        (self.cut.len(), self.unjoined.len())
    }

    fn with(
        seals: &Seals,
        there: &BTreeSet<Hash>,
        reached: &BTreeSet<Hash>,
        last: Option<Rc<Seal>>,
    ) -> Self {
        let lost = there.difference(reached).copied();
        let restore = last.as_ref().and_then(|last| last_restore(seals, last));
        let blind = restore.filter(|seal| {
            let restore = seal.restore.as_ref();
            restore.is_some_and(|restore| !restore.saw_everything)
        });
        // What the restore could not see is not later than it, and does not come from it.
        let (unjoined, cut) = match blind {
            None => (BTreeSet::new(), lost.collect()),
            Some(restore) => {
                let after = seals.reaching(restore.hash);
                let is_earlier = |hash: &Hash| {
                    let seal = seals.get(*hash);
                    !after.contains(hash) && seal.is_some_and(|seal| seal.at <= restore.at)
                };
                lost.partition(is_earlier)
            }
        };
        Self {
            last,
            cut,
            unjoined,
        }
    }
}

/// The seal of the last restore of this line, without counting those that only join.
fn last_restore<'a>(seals: &'a Seals, last: &Seal) -> Option<&'a Seal> {
    let mut seal = seals.get(last.hash)?;
    while !seal.begins_again() {
        seal = seals.before(seal)?;
    }
    Some(seal)
}
