//! What one more level of a building would cost and earn at last week's prices.

use defs::{Amount, BuildingTypeId, Defs, LinkId, MethodId, NodeId};

use super::construction::working_capital;
use super::land::at_liberty;
use super::roster::Roster;
use super::{basket_cost, crews, local_wage, local_wage_with, running_cost};
use crate::state::State;

/// Pounds a week that a fully staffed level sells for, less what it pays for inputs and wages.
pub(crate) fn profit(
    state: &State,
    defs: &Defs,
    roster: &Roster,
    node: NodeId,
    method: MethodId,
) -> f64 {
    let price = &state.nodes.market[node].price;
    let sales = basket_cost(&defs.methods[method].outputs, price);
    let costs = running_cost(defs, method, price, |profession| {
        local_wage_with(state, defs, roster, node, profession).unwrap_or(0.0)
    });
    sales - costs
}

/// Pounds that the state puts into a new level: materials, equipment, builders, and working capital.
pub(crate) fn outlay(
    state: &State,
    defs: &Defs,
    roster: &Roster,
    node: NodeId,
    building_type: BuildingTypeId,
    method: MethodId,
) -> f64 {
    let price = &state.nodes.market[node].price;
    let materials = basket_cost(&defs.buildings[building_type].construction_cost, price);
    let equipment = basket_cost(&defs.methods[method].equipment, price);
    let days = f64::from(defs.buildings[building_type].construction_days);
    let builders = builders_with(state, defs, roster, node, days);
    materials + equipment + builders + working_capital(state, defs, node, method)
}

/// Pounds for the crew of a building site over so many days.
pub(super) fn builders(state: &State, defs: &Defs, node: NodeId, days: f64) -> f64 {
    crews::wages(
        defs,
        |profession| local_wage(state, defs, node, profession),
        days,
    )
}

fn builders_with(state: &State, defs: &Defs, roster: &Roster, node: NodeId, days: f64) -> f64 {
    crews::wages(
        defs,
        |profession| local_wage_with(state, defs, roster, node, profession),
        days,
    )
}

/// Pounds for the upgrade of a link that is built from a node.
pub(crate) fn upgrade_outlay(
    state: &State,
    defs: &Defs,
    roster: &Roster,
    node: NodeId,
    link: LinkId,
) -> f64 {
    let materials = &defs.link_modes[defs.scenario.links[link].mode].upgrade_cost;
    let days = f64::from(defs.economy.freight.link_upgrade_days);
    let price = &state.nodes.market[node].price;
    basket_cost(materials, price) + builders_with(state, defs, roster, node, days)
}

/// Whether another level would find buyers, inputs, and idle workers: the local market wanted more
/// of what it makes than there was, and had enough to spare of what it uses.
pub(crate) fn has_room(
    state: &State,
    defs: &Defs,
    roster: &Roster,
    node: NodeId,
    method: MethodId,
) -> bool {
    let method = &defs.methods[method];
    let market = &state.nodes.market[node];
    let spare = |item: &Amount| market.supply[item.good] - market.demand[item.good];
    if method.outputs.is_empty() || !method.outputs.iter().all(|item| spare(item) < 0.0) {
        return false;
    }
    if !method.inputs.iter().all(|item| spare(item) >= item.amount) {
        return false;
    }
    method.workforce.iter().all(|staff| {
        let idle: f64 = roster.pops[node]
            .iter()
            .filter(|pop| state.pops.profession[**pop] == staff.profession)
            .map(|pop| at_liberty(state, defs, *pop) - state.pops.employed[*pop])
            .sum();
        idle >= f64::from(staff.workers)
    })
}
