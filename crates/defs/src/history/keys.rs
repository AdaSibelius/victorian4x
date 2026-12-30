//! Which measures a part of the history has values for.

use std::mem::discriminant;
use std::sync::Arc;

use crate::Measure;

/// Sorted, in one list for each kind of measure. When something is built or founded, only the
/// lists of its own kinds differ from those of the week before, and all others are shared.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Keys {
    kinds: Vec<Arc<[Measure]>>,
}

impl Keys {
    /// `sorted` in lists of its own, but for those that `before` has already.
    pub fn new(sorted: &[Measure], before: Option<&Self>) -> Self {
        let known = before.map_or(&[][..], |keys| &keys.kinds);
        let kinds = sorted.chunk_by(same_kind);
        let kinds = kinds.map(|kind| {
            let same = known.iter().find(|known| ***known == *kind);
            same.map_or_else(|| kind.into(), Arc::clone)
        });
        Self {
            kinds: kinds.collect(),
        }
    }

    /// Everything that either has, sharing the lists that lack nothing.
    pub fn union(&self, later: &Self) -> Self {
        let mut kinds: Vec<_> = self.kinds.iter().chain(&later.kinds).collect();
        // Stable, so of two equal lists, the later one comes last.
        kinds.sort_by_key(|kind| kind[0]);
        let kinds = kinds.chunk_by(|a, b| same_kind(&a[0], &b[0]));
        Self {
            kinds: kinds.map(join).collect(),
        }
    }

    /// Each list, and the place of its first measure among all of them.
    pub fn kinds(&self) -> impl Iterator<Item = (usize, &Arc<[Measure]>)> {
        self.kinds.iter().scan(0, |next, kind| {
            let start = *next;
            *next += kind.len();
            Some((start, kind))
        })
    }

    /// Where the measures of one kind are in `all`, a list that has them all, and where they are
    /// here.
    pub fn places_in<'a>(
        &'a self,
        all: &'a Arc<[Measure]>,
    ) -> impl Iterator<Item = (usize, usize)> + 'a {
        let mut lists = self.kinds();
        let own = lists.find(|(_, own)| same_kind(&own[0], &all[0]));
        own.into_iter().flat_map(move |(start, own)| {
            // Of a shared list, no measure has to be looked at.
            let is_shared = Arc::ptr_eq(own, all);
            let mut next = 0;
            own.iter().zip(start..).map(move |(measure, here)| {
                while !is_shared && all[next] != *measure {
                    next += 1;
                }
                next += 1;
                (next - 1, here)
            })
        })
    }

    pub fn len(&self) -> usize {
        self.kinds.iter().map(|kind| kind.len()).sum()
    }

    /// Its place among all of them.
    pub fn position(&self, measure: Measure) -> Option<usize> {
        let after = self.kinds.partition_point(|kind| kind[0] <= measure);
        let (kind, before) = self.kinds[..after].split_last()?;
        let place = kind.binary_search(&measure).ok()?;
        Some(before.iter().map(|kind| kind.len()).sum::<usize>() + place)
    }
}

fn same_kind(a: &Measure, b: &Measure) -> bool {
    discriminant(a) == discriminant(b)
}

/// One list with all measures of these, which are of one kind.
fn join(kinds: &[&Arc<[Measure]>]) -> Arc<[Measure]> {
    let latest = kinds[kinds.len() - 1];
    if kinds.iter().all(|kind| *kind == latest) {
        return Arc::clone(latest);
    }
    let mut all: Vec<_> = kinds.iter().flat_map(|kind| kind.iter().copied()).collect();
    all.sort();
    all.dedup();
    let complete = kinds.iter().find(|kind| kind[..] == all[..]);
    complete.map_or_else(|| all.into(), |kind| Arc::clone(kind))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BuildingId, GoodId, NodeId};

    const PRICE: Measure = Measure::Price(NodeId(0), GoodId(0));
    const LEVELS: [Measure; 3] = [
        Measure::BuildingLevel(BuildingId(0)),
        Measure::BuildingLevel(BuildingId(1)),
        Measure::BuildingLevel(BuildingId(2)),
    ];

    #[test]
    fn a_new_building_leaves_the_lists_of_other_kinds_shared() {
        let before = Keys::new(&[PRICE, LEVELS[0]], None);
        let after = Keys::new(&[PRICE, LEVELS[0], LEVELS[1]], Some(&before));
        assert!(Arc::ptr_eq(&before.kinds[0], &after.kinds[0]));
        assert_eq!(after.kinds.len(), 2);
        assert_eq!(after.position(PRICE), Some(0));
        assert_eq!(after.position(LEVELS[1]), Some(2));
        assert_eq!(after.position(LEVELS[2]), None);
        assert_eq!(before.position(LEVELS[1]), None);
        assert_eq!(Keys::default().position(PRICE), None);
    }

    #[test]
    fn a_union_has_what_either_has_and_shares_the_complete_lists() {
        let earlier = Keys::new(&[LEVELS[1], LEVELS[2]], None);
        let later = Keys::new(&[PRICE, LEVELS[0], LEVELS[2]], None);
        let both = earlier.union(&later);
        let expected = [PRICE, LEVELS[0], LEVELS[1], LEVELS[2]];
        assert!(both
            .kinds()
            .flat_map(|(_, kind)| kind.to_vec())
            .eq(expected));
        assert!(Arc::ptr_eq(&both.kinds[0], &later.kinds[0]));

        // Nothing is missing from what is there already.
        let again = both.union(&later);
        assert!(Arc::ptr_eq(&again.kinds[1], &both.kinds[1]));
        let grown = Keys::new(&LEVELS, None);
        assert!(Arc::ptr_eq(
            &earlier.union(&grown).kinds[0],
            &grown.kinds[0]
        ));
    }
}
