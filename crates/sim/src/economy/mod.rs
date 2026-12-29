//! The nodal economy: who makes, sells, buys, earns, and moves what, and in which order.

mod backing;
mod census;
mod construction;
mod equipment;
mod finance;
mod freight;
mod harvest;
mod labor;
mod livings;
mod market;
pub(crate) mod materials;
mod offers;
mod orders;
mod population;
mod production;
mod prospects;
mod retraining;
mod roster;
mod settlement;
mod treasury;
mod welfare;

use defs::{Amount, Defs, MethodId, NodeId, PopId, ProfessionId};

use crate::state::{Goods, State};

pub(crate) use backing::{build_privately, investable};
pub(crate) use census::{
    explain_average_standard_of_living, explain_living, explain_national_unemployment,
    explain_node_standard_of_living, explain_pop_size, explain_population, explain_price_index,
    explain_support, explain_unemployment, explain_wealth, explain_workers,
};
pub(crate) use construction::{
    cancel as cancel_project, explain_materials, explain_progress, queue as queue_construction,
    reorder as move_project,
};
pub(crate) use equipment::explain_condition;
pub(crate) use freight::{
    connects, explain_congestion_surcharge, explain_link_capacity, explain_link_cost,
    explain_link_load, explain_national_freight_load, explain_net_flow, explain_tariff_revenue,
    explain_transit_days, is_port, joined, link_load, ports, transit_days, Flows,
};
pub(crate) use labor::{explain_wage, reference_wage};
pub(crate) use market::{explain_price, explain_price_over_base, scarcity};
pub(crate) use offers::{explain_demand, explain_stock, explain_supply, top_supplier};
pub(crate) use production::{activity, explain_output, scale_by_run, throughput};
pub(crate) use prospects::{has_room, outlay, profit};
pub(crate) use roster::Roster;
pub(crate) use treasury::{
    explain_credit_left, explain_debt, explain_posting, explain_treasury, explain_week_net,
};
pub(crate) use welfare::{explain_real_wage, explain_standard_of_living};

pub(crate) fn daily(state: &mut State, defs: &Defs) {
    freight::travel(state);
    construction::work(state, defs);
}

/// Physical production, then clearing at new prices, then cash settlement at those prices.
/// What local buyers left goes on its way before owners take out their profit. Whoever earned nothing
/// so far then looks for another living, and owners look after businesses without money.
pub(crate) fn weekly(state: &mut State, defs: &Defs) {
    state.countries.open_ledgers();
    state.pops.open_savings();
    let roster = Roster::new(state);
    let payroll = labor::hire(state, defs, &roster);
    production::produce(state, defs, &payroll);
    for node in state.nodes.owner.ids() {
        market::clear(state, defs, &roster, &payroll, node);
    }
    finance::pay_wages(state, defs, &payroll);
    freight::dispatch(state, defs, &roster);
    finance::pay_dividends(state, defs, &roster);
    livings::find(state, defs, &roster);
    backing::rescue(state, defs, &roster);
    equipment::install(state, defs);
}

pub(crate) fn monthly(state: &mut State, defs: &Defs) {
    labor::adjust_wages(state, defs);
    state.pops.open_census();
    population::migrate(state, defs);
    population::grow(state, defs);
    retraining::retrain(state, defs);
    equipment::wear(state, defs);
}

pub(crate) fn yearly(state: &mut State, defs: &Defs) {
    harvest::draw(state, defs);
}

/// Pounds for one of each listed amount.
pub(crate) fn basket_cost(amounts: &[Amount], price: &Goods) -> f64 {
    amounts
        .iter()
        .map(|item| item.amount * price[item.good])
        .sum()
}

/// Pounds per week to staff and supply one level.
pub(crate) fn running_cost(
    defs: &Defs,
    method: MethodId,
    price: &Goods,
    wage: impl Fn(ProfessionId) -> f64,
) -> f64 {
    let def = &defs.methods[method];
    let wages: f64 = def
        .workforce
        .iter()
        .map(|staff| f64::from(staff.workers) * wage(staff.profession))
        .sum();
    wages + basket_cost(&def.inputs, price)
}

fn local_pop(state: &State, node: NodeId, profession: ProfessionId) -> Option<PopId> {
    let pops = &state.pops;
    let mut ids = pops.node.ids();
    ids.find(|pop| pops.node[*pop] == node && pops.profession[*pop] == profession)
}

/// Buildings that sell nothing (ports, shipyards, universities) are run by the state.
fn is_public(defs: &Defs, method: MethodId) -> bool {
    defs.methods[method].outputs.is_empty()
}
