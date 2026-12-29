//! Whose goods, fleets, and armies may be where.

use std::collections::BTreeSet;

use defs::{CountryId, IdVec, NodeId, Pact};

use crate::state::{State, TreatyTerms};

/// Whether the fleets and armies of a country may stay at a node and buy supplies there: its own,
/// one held by its side in a war, one of a country that grants passage, or its treaty port.
pub(crate) fn admits(state: &State, node: NodeId, country: CountryId) -> bool {
    let Some(holder) = state.holder(node) else {
        return false;
    };
    let diplomacy = &state.diplomacy;
    if holder == country || diplomacy.pact(holder, country, Pact::Transit).is_some() {
        return true;
    }
    let ours = diplomacy.role_of(country);
    if ours.is_some() && ours == diplomacy.role_of(holder) {
        return true;
    }
    has_treaty_port(state, node, country)
}

/// Whether a country won the right to trade freely at a node of another one.
pub(super) fn has_treaty_port(state: &State, node: NodeId, country: CountryId) -> bool {
    let mut treaties = state.diplomacy.in_force();
    treaties.any(|(_, t)| t.terms == TreatyTerms::TreatyPort(node) && t.countries[0] == country)
}

/// Between which nodes goods may travel on one day, looked up once instead of for every route.
pub(crate) struct Borders {
    holders: IdVec<NodeId, Option<CountryId>>,
    /// Pairs of countries at war with each other, both ways around.
    enemies: BTreeSet<(CountryId, CountryId)>,
    /// Pairs that grant each other passage, both ways around.
    transit: BTreeSet<(CountryId, CountryId)>,
}

impl Borders {
    pub(crate) fn new(state: &State) -> Self {
        let diplomacy = &state.diplomacy;
        let countries = || state.countries.treasury.ids();
        let pairs = countries().flat_map(|a| countries().map(move |b| (a, b)));
        let (mut enemies, mut transit) = (BTreeSet::new(), BTreeSet::new());
        for (a, b) in pairs {
            if diplomacy.war_between(a, b).is_some() {
                enemies.insert((a, b));
            }
            if diplomacy.pact(a, b, Pact::Transit).is_some() {
                transit.insert((a, b));
            }
        }
        let nodes = state.nodes.owner.ids();
        Self {
            holders: nodes.map(|node| state.holder(node)).collect(),
            enemies,
            transit,
        }
    }

    /// Whether goods may go from one node to another at all. Enemies do not trade.
    pub(crate) fn may_trade(&self, from: NodeId, to: NodeId) -> bool {
        match (self.holders[from], self.holders[to]) {
            (Some(a), Some(b)) => a == b || !self.enemies.contains(&(a, b)),
            _ => true,
        }
    }

    /// Whether goods from `origin` that reached `via` may go on to `next`: inside the country they
    /// have entered, from a frontier, or through a country that grants theirs passage.
    pub(crate) fn may_pass(&self, origin: NodeId, via: NodeId, next: NodeId) -> bool {
        let [origin, via, next] = [origin, via, next].map(|node| self.holders[node]);
        let (Some(origin), Some(host)) = (origin, via) else {
            return true;
        };
        host == origin || via == next || self.transit.contains(&(origin, host))
    }
}
