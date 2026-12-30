//! When a country founds a colony, and where.

use defs::{CountryId, Defs, NodeId, WorldCommand};

use super::{budget, order};
use crate::state::State;
use crate::{command, diplomacy, economy, government};

/// Claim the free frontier that is the cheapest to supply, once officials and money are at hand.
pub(super) fn claim(state: &mut State, defs: &Defs, country: CountryId) {
    let rules = &defs.ai.colonies;
    let months = state.date.months() - defs.scenario.start.months();
    if i64::from(months) < i64::from(rules.head_start_months)
        || budget(state, defs, country) <= 0.0
        || government::explain_bureaucracy(state, defs, country, None)
            < government::bureaucracy_needed(state, defs, country)
    {
        return;
    }
    let to_claim = |node| WorldCommand::ClaimFrontier { country, node };
    let supplies = &defs.governance.colonization.supplies;
    let price = |node: &NodeId| {
        let market = &state.nodes.market[*node];
        economy::basket_cost(supplies, &market.price)
    };
    let nodes = state.nodes.owner.ids();
    // It keeps its word in a partition as long as it does not mind the other one's anger.
    let promised = |node: &NodeId| {
        let treaty = state.diplomacy.reserved_from(*node, country);
        treaty.is_some_and(|treaty| {
            let [a, b] = state.diplomacy.treaties[treaty].countries;
            diplomacy::explain_relations(state, defs, a, b, None) >= 0.0
        })
    };
    let open = nodes
        .filter(|node| command::check(state, defs, to_claim(*node)).is_ok() && !promised(node));
    if let Some(node) = open.min_by(|a, b| price(a).total_cmp(&price(b))) {
        order(state, defs, to_claim(node));
    }
}
