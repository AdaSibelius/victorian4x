//! What one more level of a building would cost and earn at last week's prices.

use defs::{Amount, BuildingTypeId, Defs, MethodId, NodeId};

use super::construction::working_capital;
use super::{basket_cost, local_pop, running_cost};
use crate::state::State;

/// Pounds a week that a fully staffed level sells for, less what it pays for inputs and wages.
pub(crate) fn profit(state: &State, defs: &Defs, node: NodeId, method: MethodId) -> f64 {
    let price = &state.nodes.market[node].price;
    let sales = basket_cost(&defs.methods[method].outputs, price);
    let costs = running_cost(defs, method, price, |profession| {
        local_pop(state, node, profession).map_or(0.0, |pop| state.pops.wage[pop])
    });
    sales - costs
}

/// Pounds that the state puts into a new level: materials, equipment, and working capital.
pub(crate) fn outlay(
    state: &State,
    defs: &Defs,
    node: NodeId,
    building_type: BuildingTypeId,
    method: MethodId,
) -> f64 {
    let price = &state.nodes.market[node].price;
    let materials = basket_cost(&defs.buildings[building_type].construction_cost, price);
    let equipment = basket_cost(&defs.methods[method].equipment, price);
    materials + equipment + working_capital(state, defs, node, method)
}

/// Whether another level would find buyers, inputs, and idle workers: the local market wanted more
/// of what it makes than there was, and had enough to spare of what it uses.
pub(crate) fn has_room(state: &State, defs: &Defs, node: NodeId, method: MethodId) -> bool {
    let method = &defs.methods[method];
    let market = &state.nodes.market[node];
    let spare = |item: &Amount| market.supply[item.good] - market.demand[item.good];
    let wanted = !method.outputs.is_empty() && method.outputs.iter().all(|item| spare(item) < 0.0);
    let supplied = method.inputs.iter().all(|item| spare(item) >= item.amount);
    let staffed = method.workforce.iter().all(|staff| {
        local_pop(state, node, staff.profession).is_some_and(|pop| {
            let workers = state.pops.size[pop] * defs.economy.labor.workforce_share;
            workers - state.pops.employed[pop] >= f64::from(staff.workers)
        })
    });
    wanted && supplied && staffed
}
