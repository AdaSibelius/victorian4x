//! How many markets a group has, how many of them are short, and which two are its ends.

use std::thread;

use defs::{GoodId, Measure, NodeId};

use crate::alerts::DEAR;
use crate::facts::Facts;
use crate::shell::Scope;

pub type Market = (NodeId, GoodId);
/// By the number of the group. `None` where nothing in scope belongs to it.
type Spans = Vec<Option<Span>>;

/// Places that one thread looks at: enough for any country, so only World shares them out.
const SHARE: usize = 600;

#[derive(Clone)]
pub struct Span {
    pub markets: usize,
    pub short: usize,
    pub most: (Market, f64),
    pub least: (Market, f64),
}

impl Span {
    /// `later` comes after this one on the map, so of equal ends its own stay.
    fn join(&mut self, later: &Self) {
        self.markets += later.markets;
        self.short += later.short;
        if later.most.1 > self.most.1 {
            self.most = later.most;
        }
        if later.least.1 < self.least.1 {
            self.least = later.least;
        }
    }
}

/// `measure` decides which market of a group is its most and its least. Of equals, the first one
/// on the map. A market without trade is an end only if the whole group has none.
pub fn of(
    facts: Facts<'_>,
    scope: Scope,
    measure: fn(NodeId, GoodId) -> Measure,
    group_of: fn(Market) -> usize,
) -> Vec<Span> {
    let nodes = facts.snapshot.owners.ids();
    let nodes = nodes.filter(|node| scope == Scope::World || facts.is_ours(*node));
    let nodes: Vec<NodeId> = nodes.collect();
    let look_at = |nodes: &[NodeId]| {
        let mut spans = Spans::new();
        for node in nodes {
            add_place(&mut spans, facts, *node, measure, group_of);
        }
        spans
    };
    let mut shares = nodes.chunks(SHARE);
    let first = shares.next().unwrap_or_default();
    let spans = thread::scope(|threads| {
        let others = shares.map(|nodes| threads.spawn(|| look_at(nodes)));
        let others: Vec<_> = others.collect();
        let mut spans = look_at(first);
        for other in others {
            let other = other.join().expect("reading figures does not panic");
            for (group, span) in other.into_iter().enumerate() {
                if let Some(span) = span {
                    add(&mut spans, group, span);
                }
            }
        }
        spans
    });
    spans.into_iter().flatten().collect()
}

fn add_place(
    spans: &mut Spans,
    facts: Facts<'_>,
    node: NodeId,
    measure: fn(NodeId, GoodId) -> Measure,
    group_of: fn(Market) -> usize,
) {
    let supplies = facts.markets_at(node, Measure::Supply);
    let demands = facts.markets_at(node, Measure::Demand);
    let trades = supplies
        .zip(demands)
        .map(|((_, supply), (_, demand))| supply != 0.0 || demand != 0.0);
    // Every market has all of these figures, in the same order.
    for ((good, value), is_traded) in facts.markets_at(node, measure).zip(trades) {
        let market = (node, good);
        let [most, least] = if is_traded {
            [value; 2]
        } else {
            [f64::NEG_INFINITY, f64::INFINITY]
        };
        let one = Span {
            markets: 1,
            short: 0,
            most: (market, most),
            least: (market, least),
        };
        add(spans, group_of(market), one);
    }
    let rises = facts.markets_at(node, Measure::PriceOverNormal);
    for (good, _) in rises.filter(|(_, rise)| *rise >= DEAR) {
        if let Some(Some(span)) = spans.get_mut(group_of((node, good))) {
            span.short += 1;
        }
    }
}

fn add(spans: &mut Spans, group: usize, later: Span) {
    if spans.len() <= group {
        spans.resize(group + 1, None);
    }
    match &mut spans[group] {
        Some(span) => span.join(&later),
        none => *none = Some(later),
    }
}

#[cfg(test)]
mod tests {
    use defs::Id;

    use super::*;
    use crate::ui::tests::earth_map::{earth_with_trade, EARTH_1836};

    /// The World has more places than one thread looks at. A plain search finds the same.
    #[test]
    fn shared_out_places_give_the_same_groups_as_a_search() {
        // Without trade, the base price of the other places is no end.
        let is_trading = |node: NodeId| !node.0.is_multiple_of(3);
        let mut snapshot = earth_with_trade(is_trading);
        // Ends in the first, a middle, and the last share, some of them equal. There is no trade
        // at the first of them.
        for (node, price) in [(3, 900.0), (1_300, 900.0), (2_400, 0.001), (2_450, 0.001)] {
            let price_there = Measure::Price(NodeId(node), GoodId(node as u16 % 2));
            let figure = snapshot.figures.get_mut(&price_there);
            figure.expect("every good has a price").value = price;
        }
        for node in (0..2_500).step_by(7) {
            let rise = Measure::PriceOverNormal(NodeId(node), GoodId(0));
            snapshot.figures.get_mut(&rise).expect("as above").value = DEAR;
        }
        let facts = Facts {
            defs: &EARTH_1836,
            snapshot: &snapshot,
        };
        let found = of(facts, Scope::World, Measure::Price, |(_, good)| {
            good.index()
        });
        assert_eq!(found.len(), EARTH_1836.goods.len());
        for (good, span) in EARTH_1836.goods.ids().zip(&found) {
            let value = |measure| facts.value(measure).expect("it is projected");
            let nodes: Vec<NodeId> = snapshot.owners.ids().collect();
            let trading = || nodes.iter().copied().filter(|node| is_trading(*node));
            let price = |node: &NodeId| value(Measure::Price(*node, good));
            let of_first = |a: &NodeId, b: &NodeId| b.cmp(a);
            let most = trading().max_by(|a, b| price(a).total_cmp(&price(b)).then(of_first(a, b)));
            let least = trading().min_by(|a, b| price(a).total_cmp(&price(b)).then(a.cmp(b)));
            let is_short = |node: &&NodeId| value(Measure::PriceOverNormal(**node, good)) >= DEAR;
            assert_eq!(span.markets, nodes.len());
            assert_eq!(span.short, nodes.iter().filter(is_short).count());
            assert_eq!(Some(span.most.0), most.map(|node| (node, good)));
            assert_eq!(Some(span.least.0), least.map(|node| (node, good)));
        }
    }
}
