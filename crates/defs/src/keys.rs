//! Which measures there are values for, on one day or over a part of the history.

use std::mem::discriminant;
use std::sync::Arc;

use crate::{Id, Measure};

/// Sorted, in one list for each kind of measure. When something is built or founded, only the
/// lists of its own kinds differ from those of the week before, and all others are shared.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Keys {
    kinds: Vec<Kind>,
}

#[derive(Clone, Debug, PartialEq)]
struct Kind {
    /// The first of `all`, at hand for whoever searches for a kind.
    first: Measure,
    /// Its place among the measures of all kinds.
    start: usize,
    all: Arc<[Measure]>,
}

impl Keys {
    /// `sorted` in lists of its own.
    pub fn new(sorted: &[Measure]) -> Self {
        sorted.chunk_by(same_kind).map(Arc::from).collect()
    }

    /// The same, with the lists of `before` where those are equal.
    pub fn sharing(&self, before: &Self) -> Self {
        let kinds = self.kinds().map(|(_, kind)| {
            let same = before.kinds().find(|(_, known)| *known == kind);
            Arc::clone(same.map_or(kind, |(_, known)| known))
        });
        kinds.collect()
    }

    /// Everything that either has, sharing the lists that lack nothing.
    pub fn union(&self, later: &Self) -> Self {
        let kinds = self.kinds().chain(later.kinds());
        let mut kinds: Vec<_> = kinds.map(|(_, kind)| kind).collect();
        // Stable, so of two equal lists, the later one comes last.
        kinds.sort_by_key(|kind| kind[0]);
        let kinds = kinds.chunk_by(|a, b| same_kind(&a[0], &b[0]));
        kinds.map(join).collect()
    }

    /// Each list, and the place of its first measure among all of them.
    pub fn kinds(&self) -> impl Iterator<Item = (usize, &Arc<[Measure]>)> {
        self.kinds.iter().map(|kind| (kind.start, &kind.all))
    }

    /// The measures from `first` on that are of its kind, and the place of the first of them.
    pub fn from(&self, first: Measure) -> (usize, &[Measure]) {
        let Some(kind) = self.kind_of(first) else {
            return (0, &[]);
        };
        let before = kind.all.partition_point(|measure| *measure < first);
        (kind.start + before, &kind.all[before..])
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
        let last = self.kinds.last();
        last.map_or(0, |kind| kind.start + kind.all.len())
    }

    /// To look at each is quicker than to compare whole measures, and those of markets, which are
    /// by far the most, come first.
    fn kind_of(&self, measure: Measure) -> Option<&Kind> {
        let mut kinds = self.kinds.iter();
        kinds.find(|kind| same_kind(&kind.first, &measure))
    }

    /// Its place among all of them.
    pub fn position(&self, measure: Measure) -> Option<usize> {
        let kind = self.kind_of(measure)?;
        let place = place_in_grid(measure, &kind.all);
        let place = place.or_else(|| kind.all.binary_search(&measure).ok());
        Some(kind.start + place?)
    }
}

/// From lists of one kind each, in their order.
impl FromIterator<Arc<[Measure]>> for Keys {
    fn from_iter<I: IntoIterator<Item = Arc<[Measure]>>>(lists: I) -> Self {
        let kinds = lists.into_iter().scan(0, |next, all| {
            let start = *next;
            *next += all.len();
            let first = all[0];
            Some(Kind { first, start, all })
        });
        Self {
            kinds: kinds.collect(),
        }
    }
}

/// Every good has a market at every place, so the place of a market in its list need not be
/// searched for. Screens ask for hundreds of thousands of them at once.
fn place_in_grid(measure: Measure, kind: &[Measure]) -> Option<usize> {
    let (node, good) = measure.market()?;
    let (_, last_good) = kind.last()?.market()?;
    let place = node.index() * (last_good.index() + 1) + good.index();
    (kind.get(place) == Some(&measure)).then_some(place)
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
        let before = Keys::new(&[PRICE, LEVELS[0]]);
        let after = Keys::new(&[PRICE, LEVELS[0], LEVELS[1]]).sharing(&before);
        assert!(Arc::ptr_eq(&before.kinds[0].all, &after.kinds[0].all));
        assert_eq!(after.kinds.len(), 2);
        assert_eq!(after.position(PRICE), Some(0));
        assert_eq!(after.position(LEVELS[1]), Some(2));
        assert_eq!(after.position(LEVELS[2]), None);
        assert_eq!(before.position(LEVELS[1]), None);
        assert_eq!(Keys::default().position(PRICE), None);
    }

    #[test]
    fn a_market_is_found_whether_or_not_all_others_are_there() {
        let price = |(node, good)| Measure::Price(NodeId(node), GoodId(good));
        let mut prices = [(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2)]
            .map(price)
            .to_vec();
        for _ in 0..prices.len() {
            let keys = Keys::new(&prices);
            for (place, measure) in prices.iter().enumerate() {
                assert_eq!(
                    keys.position(*measure),
                    Some(place),
                    "{measure:?} in {prices:?}"
                );
            }
            assert_eq!(keys.position(price((0, 3))), None);
            assert_eq!(keys.position(price((2, 0))), None);
            let gone = prices.remove(prices.len() / 2);
            assert_eq!(Keys::new(&prices).position(gone), None);
        }
    }

    #[test]
    fn what_follows_a_measure_ends_with_its_kind() {
        let keys = Keys::new(&[PRICE, LEVELS[0], LEVELS[2]]);
        assert_eq!(keys.from(PRICE), (0, &[PRICE][..]));
        assert_eq!(keys.from(LEVELS[0]), (1, &[LEVELS[0], LEVELS[2]][..]));
        // There is no second level, so the third one is next.
        assert_eq!(keys.from(LEVELS[1]), (2, &[LEVELS[2]][..]));
        let stock = Measure::Stock(NodeId(0), GoodId(0));
        assert!(keys.from(stock).1.is_empty());
    }

    #[test]
    fn a_union_has_what_either_has_and_shares_the_complete_lists() {
        let earlier = Keys::new(&[LEVELS[1], LEVELS[2]]);
        let later = Keys::new(&[PRICE, LEVELS[0], LEVELS[2]]);
        let both = earlier.union(&later);
        let expected = [PRICE, LEVELS[0], LEVELS[1], LEVELS[2]];
        assert!(both
            .kinds()
            .flat_map(|(_, kind)| kind.to_vec())
            .eq(expected));
        assert!(Arc::ptr_eq(&both.kinds[0].all, &later.kinds[0].all));

        // Nothing is missing from what is there already.
        let again = both.union(&later);
        assert!(Arc::ptr_eq(&again.kinds[1].all, &both.kinds[1].all));
        let grown = Keys::new(&LEVELS);
        assert!(Arc::ptr_eq(
            &earlier.union(&grown).kinds[0].all,
            &grown.kinds[0].all
        ));
    }
}
