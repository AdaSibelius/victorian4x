//! Who is winning, and what peace is worth to each side.

use defs::{Cause, Concert, CountryId, Defs, Demand, Demands, NodeId, PopId, Term, WarId};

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
    for (side, Side { claims, .. }) in conflict.sides.iter().enumerate() {
        for node in claims.iter().filter_map(|claim| claim.demand.node()) {
            let holder = state.holder(node).and_then(|h| conflict.side_of(h));
            if holder == Some(side) {
                sum.add(Cause::WarGoal(node), for_side(side, rules.war_goal));
            }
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
pub(super) fn share_of_people(state: &State, node: NodeId, countries: &[CountryId]) -> f64 {
    let all = people_under(state, countries);
    share_at(state, node, state.pops_at(node), countries, all)
}

/// All people at the nodes that these countries own.
fn people_under(state: &State, countries: &[CountryId]) -> f64 {
    let owner = |pop: &PopId| state.nodes.owner[state.pops.node[*pop]];
    let ours = |pop: &PopId| owner(pop).is_some_and(|owner| countries.contains(&owner));
    let pops = state.pops.node.ids().filter(ours);
    pops.fold(0.0, |sum, pop| sum + state.pops.size[pop])
}

/// Share of `all` people under these countries' laws who live at a node, where the `local` pops
/// are.
pub(crate) fn share_at(
    state: &State,
    node: NodeId,
    local: impl Iterator<Item = PopId>,
    countries: &[CountryId],
    all: f64,
) -> f64 {
    let owner = state.nodes.owner[node];
    if all > 0.0 && owner.is_some_and(|owner| countries.contains(&owner)) {
        local.fold(0.0, |sum, pop| sum + state.pops.size[pop]) / all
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
    let conflict = &state.diplomacy.wars[war];
    let mut sum = Sum::new(out);
    let score = explain(state, defs, war, None);
    sum.add(Cause::WarScore, -for_side(side, score));
    let tired = explain_exhaustion(state, defs, war, side, None);
    sum.add(Cause::Concert(Concert::Exhaustion), tired);
    let Side { members, .. } = &conflict.sides[side];
    subtract_costs(&mut sum, state, defs, members, demands);
    sum.total()
}

/// Points by which a war has worn out one side: by the months it lasts, the losses, and the trade
/// that stands still. Nothing before the war.
pub(crate) fn explain_exhaustion(
    state: &State,
    defs: &Defs,
    war: WarId,
    side: usize,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let (peace, pressure) = (&defs.diplomacy.peace, &defs.diplomacy.pressure);
    let conflict = &state.diplomacy.wars[war];
    let WarPhase::Fought { since } = conflict.phase else {
        return 0.0;
    };
    let mut sum = Sum::new(out);
    let months = (state.days_elapsed - since) as f64 / DAYS_PER_MONTH;
    sum.add(Cause::WarWeariness, peace.weariness_per_month * months);
    let ours = &conflict.sides[side];
    let lost = pressure.own_losses * ours.losses;
    sum.add(Cause::Concert(Concert::OwnLosses), lost);
    let stopped = pressure.own_trade_stopped * ours.trade_stopped;
    sum.add(Cause::Concert(Concert::OwnTradeStopped), stopped);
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
        let share = |node| share_of_people(state, node, members);
        let cost = explain_cost(defs, demand, share, None);
        sum.add(Cause::Demanded(demand), -cost);
    }
}

/// Points that granting a demand costs a side, with the `share` of its people at a node.
pub(crate) fn explain_cost(
    defs: &Defs,
    demand: Demand,
    share: impl Fn(NodeId) -> f64,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let rules = &defs.diplomacy.peace;
    let mut sum = Sum::new(out);
    match demand {
        Demand::Cession(node) => {
            sum.add(Cause::Whole, rules.cession);
            sum.scale(Cause::Node(node), share(node));
        }
        Demand::TreatyPort(_) => sum.add(Cause::AsSet, rules.treaty_port),
        Demand::Reparations => sum.add(Cause::AsSet, rules.reparations),
        Demand::DebtService => sum.add(Cause::AsSet, defs.diplomacy.pressure.debt_service),
    }
    sum.total()
}
