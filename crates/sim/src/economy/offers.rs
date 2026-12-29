//! Who offers and who orders a good at a node.

use defs::{BuildingId, Cause, GoodId, NodeId, Term};

use super::orders::Priority;
use crate::explain::Sum;
use crate::state::{Market, State};

/// Units offered at the last clearing, by the building that made them.
pub(crate) fn explain_supply(market: &Market, good: GoodId, out: Option<&mut Vec<Term>>) -> f64 {
    let mut sum = Sum::new(out);
    for (building, amount) in offered(market, good) {
        sum.add(Cause::Building(building), amount);
    }
    sum.add_rest(market.supply[good]);
    sum.total()
}

/// The building that offered the most at the last clearing; the older one if two did.
pub(crate) fn top_supplier(market: &Market, good: GoodId) -> Option<BuildingId> {
    let mut top: Option<(BuildingId, f64)> = None;
    for (building, amount) in offered(market, good) {
        if top.is_none_or(|(_, most)| amount > most) {
            top = Some((building, amount));
        }
    }
    top.map(|(building, _)| building)
}

fn offered(market: &Market, good: GoodId) -> impl Iterator<Item = (BuildingId, f64)> + '_ {
    let offers = market.offers.range(by_any_building(good));
    offers.map(|((_, building), amount)| (*building, *amount))
}

/// Units ordered at the last clearing, by the class in which orders are served.
pub(crate) fn explain_demand(market: &Market, good: GoodId, out: Option<&mut Vec<Term>>) -> f64 {
    let mut sum = Sum::new(out);
    for class in Priority::ORDER {
        let ordered = market.orders[class as usize][good];
        if ordered > 0.0 {
            sum.add(class.cause(), ordered);
        }
    }
    sum.add_rest(market.demand[good]);
    sum.total()
}

/// Units for sale at a node now, by the building that made them. `local` are all buildings there.
pub(crate) fn explain_stock(
    state: &State,
    node: NodeId,
    local: impl Iterator<Item = BuildingId>,
    good: GoodId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let mut sum = Sum::new(out);
    for building in local {
        let stored = state.buildings.outputs[building][good];
        if stored > 0.0 {
            sum.add(Cause::Building(building), stored);
        }
    }
    for ((_, building), stored) in state.nodes.depot[node].range(by_any_building(good)) {
        sum.add(Cause::Building(*building), *stored);
    }
    sum.total()
}

fn by_any_building(good: GoodId) -> std::ops::RangeInclusive<(GoodId, BuildingId)> {
    (good, BuildingId(0))..=(good, BuildingId(u32::MAX))
}
