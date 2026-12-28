//! Who is winning, and what peace is worth to each side.

use defs::{Cause, CountryId, Defs, Demand, Demands, NodeId, Term, WarId};

use crate::explain::Sum;
use crate::state::{Side, State, WarPhase};

const MOST: f64 = 100.0;
const DAYS_PER_MONTH: f64 = 30.0;

/// From -100 to 100: above 0, those who made the demands are winning.
pub(crate) fn explain(state: &State, defs: &Defs, war: WarId, out: Option<&mut Vec<Term>>) -> f64 {
    let rules = &defs.diplomacy.peace;
    let conflict = &state.diplomacy.wars[war];
    let mut sum = Sum::new(out);
    for (node, occupier) in &state.diplomacy.occupied {
        let Some(side) = conflict.side_of(*occupier) else {
            continue;
        };
        let share = share_of_people(state, *node, &conflict.sides[1 - side].members);
        sum.add(
            Cause::Occupied(*node),
            for_side(side, rules.occupation * share),
        );
    }
    for node in conflict.demands.iter().filter_map(Demand::node) {
        let holder = state.holder(node).and_then(|h| conflict.side_of(h));
        if holder == Some(0) {
            sum.add(Cause::WarGoal(node), rules.war_goal);
        }
    }
    let [first, second] = &conflict.sides;
    let battles = second.losses - first.losses;
    sum.add(Cause::Battles, rules.battles * battles);
    let stopped = second.trade_stopped - first.trade_stopped;
    sum.add(Cause::TradeStopped, rules.trade_stopped * stopped);
    let beyond = sum.total() - sum.total().clamp(-MOST, MOST);
    if beyond != 0.0 {
        sum.add(Cause::Limit, -beyond);
    }
    sum.total()
}

/// A score of the first side as `side` sees it, and the other way round.
pub(super) fn for_side(side: usize, score: f64) -> f64 {
    if side == 0 {
        score
    } else {
        -score
    }
}

pub(crate) fn score_for(state: &State, defs: &Defs, war: WarId, side: usize) -> f64 {
    for_side(side, explain(state, defs, war, None))
}

/// Share of all people under these countries' laws who live at a node.
fn share_of_people(state: &State, node: NodeId, countries: &[CountryId]) -> f64 {
    let (mut here, mut all) = (0.0, 0.0);
    for pop in state.pops.node.ids() {
        let at = state.pops.node[pop];
        if state.nodes.owner[at].is_some_and(|owner| countries.contains(&owner)) {
            all += state.pops.size[pop];
            if at == node {
                here += state.pops.size[pop];
            }
        }
    }
    if all > 0.0 {
        here / all
    } else {
        0.0
    }
}

/// How ready a side is to sign a peace that grants the other side `demands`. From 0 on, it is
/// better than to fight on.
pub(crate) fn explain_acceptance(
    state: &State,
    defs: &Defs,
    war: WarId,
    side: usize,
    demands: &Demands,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let rules = &defs.diplomacy.peace;
    let conflict = &state.diplomacy.wars[war];
    let mut sum = Sum::new(out);
    let score = explain(state, defs, war, None);
    sum.add(Cause::WarScore, -for_side(side, score));
    if let WarPhase::Fought { since } = conflict.phase {
        let months = (state.days_elapsed - since) as f64 / DAYS_PER_MONTH;
        sum.add(Cause::WarWeariness, rules.weariness_per_month * months);
    }
    let Side { members, .. } = &conflict.sides[side];
    subtract_costs(&mut sum, state, defs, members, demands);
    sum.total()
}

pub(super) fn subtract_costs(
    sum: &mut Sum,
    state: &State,
    defs: &Defs,
    members: &[CountryId],
    demands: &Demands,
) {
    for demand in demands.iter() {
        let cost = explain_cost(state, defs, members, demand, None);
        sum.add(Cause::Demanded(demand), -cost);
    }
}

/// Points that granting a demand costs a side with these members.
pub(super) fn explain_cost(
    state: &State,
    defs: &Defs,
    members: &[CountryId],
    demand: Demand,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let rules = &defs.diplomacy.peace;
    let mut sum = Sum::new(out);
    match demand {
        Demand::Cession(node) => {
            sum.add(Cause::Whole, rules.cession);
            sum.scale(Cause::Node(node), share_of_people(state, node, members));
        }
        Demand::TreatyPort(_) => sum.add(Cause::AsSet, rules.treaty_port),
        Demand::Reparations => sum.add(Cause::AsSet, rules.reparations),
    }
    sum.total()
}
