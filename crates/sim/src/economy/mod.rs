//! The nodal economy: who makes, sells, buys, earns, and moves what, and in which order.

mod backing;
mod bank;
mod bondage;
mod bonds;
mod capital;
mod census;
pub(crate) mod companies;
mod construction;
mod crews;
mod emigration;
mod equipment;
mod finance;
mod freight;
mod harvest;
mod labor;
mod land;
mod livings;
mod market;
pub(crate) mod materials;
mod occupations;
mod offers;
mod orders;
mod population;
mod production;
mod prospects;
mod relief;
mod retraining;
mod roster;
mod settlement;
mod taxes;
mod treasury;
mod welfare;

use defs::{Amount, Defs, MethodId, NodeId, PopId, ProfessionId};

use crate::state::{Goods, State};

pub(crate) use backing::{build_privately, investable};
pub(crate) use bank::{explain_money, explain_notes, explain_notes_share, explain_prices_paid};
pub(crate) use bondage::{explain_unpaid_work, in_bondage};
pub(crate) use bonds::{
    borrow, explain_debt, explain_debt_years, explain_interest_asked, explain_reserve, has_credit,
    repay, repay_lender, DAYS_PER_YEAR,
};
pub(crate) use capital::{owners_by_node, owners_of};
pub(crate) use census::{
    explain_average_standard_of_living, explain_node_standard_of_living, explain_pop_size,
    explain_population, explain_price_index, explain_support, explain_wealth,
};
pub(crate) use construction::{
    cancel as cancel_project, explain_materials, explain_progress, queue as queue_construction,
    reorder as move_project,
};
pub(crate) use equipment::explain_condition;
pub(crate) use finance::has_owners;
pub(crate) use freight::{
    connects, explain_congestion_surcharge, explain_link_capacity, explain_link_cost,
    explain_link_load, explain_national_freight_load, explain_net_flow, explain_tariff_revenue,
    explain_transit_days, is_port, joined, link_load, ports, transit_days, Flows,
};
pub(crate) use labor::{explain_wage, reference_wage, wages_on_offer};
pub(crate) use market::{explain_price, explain_price_over_normal, scarcity};
pub(crate) use occupations::{
    explain_living, explain_national_unemployment, explain_unemployment, explain_workers,
};
pub(crate) use offers::{explain_demand, explain_stock, explain_supply, top_supplier};
pub(crate) use production::{activity, explain_output, scale_by_run, throughput};
pub(crate) use prospects::{has_room, outlay, profit, upgrade_outlay};
pub(crate) use roster::Roster;
pub(crate) use treasury::{explain_posting, explain_treasury, explain_week_net};
pub(crate) use welfare::{explain_real_wage, explain_standard_of_living};

pub(crate) fn daily(state: &mut State, defs: &Defs) {
    freight::travel(state);
    construction::work(state, defs);
}

/// A state first makes sure of its reserve. Then follow physical production, then clearing at new prices, then cash settlement at those prices.
/// What local buyers left goes on its way before owners take out their profit. Whoever earned nothing
/// so far then looks for another living, some of them with the links and building sites or from
/// the state, and companies and owners look after businesses without money. Companies pay out what they
/// do not need for that.
pub(crate) fn weekly(state: &mut State, defs: &Defs) {
    treasury::average(state, defs);
    state.countries.open_ledgers();
    state.pops.open_savings();
    bonds::balance(state, defs);
    bondage::abolish(state, defs);
    let roster = Roster::new(state);
    companies::open_week(state, defs, &roster);
    let payroll = labor::hire(state, defs, &roster);
    production::produce(state, defs, &payroll);
    for node in state.nodes.owner.ids() {
        market::clear(state, defs, &roster, &payroll, node);
    }
    companies::repair(state, defs);
    finance::pay_wages(state, defs, &payroll);
    let takings = freight::dispatch(state, defs, &roster);
    let crews = companies::collect_fares(state, defs, &takings);
    finance::pass_on(state, defs, &roster);
    livings::find(state, defs, &roster, &crews);
    relief::relieve(state, defs, &roster);
    backing::rescue(state, defs, &roster);
    companies::pay_out(state, defs, &roster);
    equipment::install(state, defs);
    companies::close_week(state);
}

pub(crate) fn monthly(state: &mut State, defs: &Defs) {
    bank::follow_prices(state, defs);
    labor::adjust_wages(state, defs);
    bonds::pay_interest(state, defs);
    bank::issue_notes(state, defs);
    state.pops.open_census();
    population::migrate(state, defs);
    emigration::emigrate(state, defs);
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

/// Free and enslaved people of a trade at a node.
fn local_pops(
    state: &State,
    node: NodeId,
    profession: ProfessionId,
) -> impl Iterator<Item = PopId> + '_ {
    let pops = &state.pops;
    let ids = pops.node.ids();
    ids.filter(move |pop| pops.node[*pop] == node && pops.profession[*pop] == profession)
}

/// Pounds a week that a worker costs whoever employs them: the wage of the free, or the keep of
/// enslaved people where nobody else has the trade.
fn local_wage(state: &State, defs: &Defs, node: NodeId, profession: ProfessionId) -> Option<f64> {
    let pops = || local_pops(state, node, profession);
    let free = pops().find(|pop| !state.pops.enslaved[*pop]);
    let pop = free.or_else(|| pops().next())?;
    Some(bondage::cost_of(state, defs, pop))
}

pub(super) fn local_wage_with(
    state: &State,
    defs: &Defs,
    roster: &Roster,
    node: NodeId,
    profession: ProfessionId,
) -> Option<f64> {
    let [free, enslaved] = roster.of_trade((node, profession));
    let pop = free.or(enslaved)?;
    Some(bondage::cost_of(state, defs, pop))
}

/// Buildings that sell nothing (ports, shipyards, universities) are run by the state.
fn is_public(defs: &Defs, method: MethodId) -> bool {
    defs.methods[method].outputs.is_empty()
}
