//! Whose goods, fleets, and armies may be where.

use defs::{CountryId, NodeId, Pact};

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

/// Whether goods may go from one node to another at all. Enemies do not trade.
pub(crate) fn may_trade(state: &State, from: NodeId, to: NodeId) -> bool {
    match (state.holder(from), state.holder(to)) {
        (Some(a), Some(b)) => state.diplomacy.war_between(a, b).is_none(),
        _ => true,
    }
}

/// Whether goods from `origin` that reached `via` may go on to `next`: inside the country they
/// have entered, from a frontier, or through a country that grants theirs passage.
pub(crate) fn may_pass(state: &State, origin: NodeId, via: NodeId, next: NodeId) -> bool {
    let [origin, via, next] = [origin, via, next].map(|node| state.holder(node));
    let (Some(origin), Some(host)) = (origin, via) else {
        return true;
    };
    let diplomacy = &state.diplomacy;
    host == origin || via == next || diplomacy.pact(origin, host, Pact::Transit).is_some()
}
