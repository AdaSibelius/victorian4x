//! Wages, dividends, and the taxes on profits and on every income.

use defs::{BuildingId, Defs, NodeId, PopId, Posting};

use super::labor::{funding, Payroll};
use super::livings::is_owner;
use super::orders::weekly_cost;
use super::roster::Roster;
use super::settlement::spend;
use super::{bondage, companies, equipment, is_public};
use crate::state::{Savings, Source, State};

#[derive(Clone, Copy)]
pub(super) enum Income {
    Wages,
    Dividends,
    Freight,
    StatePay,
    Service,
    Building,
    Rent,
    /// On bonds.
    Interest,
}

impl Income {
    fn entry(self, savings: &mut Savings) -> &mut f64 {
        match self {
            Self::Wages => &mut savings.wages,
            Self::Dividends => &mut savings.dividends,
            Self::Freight => &mut savings.freight,
            Self::StatePay => &mut savings.state_pay,
            Self::Service => &mut savings.service,
            Self::Building => &mut savings.building,
            Self::Rent => &mut savings.rent,
            Self::Interest => &mut savings.interest,
        }
    }
}

pub(super) fn pay_wages(state: &mut State, defs: &Defs, payroll: &Payroll) {
    for wages in &payroll.wages {
        match funding(state, defs, wages.building) {
            (true, Some(country)) => {
                let source = Source::Building(wages.building);
                state
                    .countries
                    .post(country, Posting::PublicWages, source, -wages.pounds);
            }
            _ => spend(&mut state.buildings.cash[wages.building], wages.pounds),
        }
        let node = state.buildings.node[wages.building];
        if state.pops.enslaved[wages.pop] {
            bondage::keep_at_work(state, wages.pop, wages.workers, wages.pounds);
        } else {
            receive(state, node, wages.pop, wages.pounds, Income::Wages);
        }
    }
}

/// Buildings keep their working capital and the price of the equipment they still need, and
/// pass on part of the rest to their owners or their company, after the tax of the state they are in.
pub(super) fn pass_on(state: &mut State, defs: &Defs, roster: &Roster) {
    for building in state.buildings.node.ids() {
        if is_public(defs, state.buildings.method[building]) {
            continue;
        }
        companies::record_earnings(state, defs, building);
        let reserve = reserve(state, defs, roster, building);
        let profit = state.buildings.cash[building] - reserve;
        let node = state.buildings.node[building];
        if profit <= 0.0 {
            continue;
        }
        let paid = profit * defs.economy.industry.dividend_share;
        if state.companies.sites.contains_key(&building) {
            pass_on_to_company(state, building, paid);
            continue;
        }
        let owners = owners(state, defs, roster, node);
        let people: f64 = owners.iter().map(|pop| state.pops.size[*pop]).sum();
        if people > 0.0 {
            state.buildings.cash[building] -= paid;
            let kept = paid - tax_profit(state, building, paid);
            pay_by_size(state, node, &owners, kept, Income::Dividends);
        }
    }
}

/// Whether somebody at a node could own a business there.
pub(crate) fn has_owners(state: &State, defs: &Defs, roster: &Roster, node: NodeId) -> bool {
    let owners = owners(state, defs, roster, node);
    owners.iter().any(|pop| state.pops.size[*pop] > 0.0)
}

fn pass_on_to_company(state: &mut State, building: BuildingId, pounds: f64) {
    state.buildings.cash[building] -= pounds;
    let tax = tax_profit(state, building, pounds);
    let site = state.companies.sites.get_mut(&building);
    let site = site.expect("only the places of a company pass anything on to it");
    (site.passed_on, site.profit_tax) = (pounds, tax);
    let company = site.company;
    state
        .companies
        .post(company, |accounts| &mut accounts.passed_on, pounds);
    state
        .companies
        .post(company, |accounts| &mut accounts.profit_tax, -tax);
}

/// The state that a business is in takes its part of what it passes on.
fn tax_profit(state: &mut State, building: BuildingId, pounds: f64) -> f64 {
    let Some(country) = state.governor(state.buildings.node[building]) else {
        return 0.0;
    };
    let tax = pounds * state.countries.rates[country].profit_tax;
    if tax > 0.0 {
        let source = Source::Building(building);
        let posting = Posting::ProfitTax;
        state.countries.post(country, posting, source, tax);
    }
    tax
}

/// Everyone in these pops, who are not empty, gets the same part of money earned at a node.
pub(super) fn pay_by_size(
    state: &mut State,
    earned_at: NodeId,
    pops: &[PopId],
    pounds: f64,
    income: Income,
) {
    let people: f64 = pops.iter().map(|pop| state.pops.size[*pop]).sum();
    for pop in pops {
        let part = pounds * state.pops.size[*pop] / people;
        receive(state, earned_at, *pop, part, income);
    }
}

fn reserve(state: &State, defs: &Defs, roster: &Roster, building: BuildingId) -> f64 {
    let price = &state.nodes.market[state.buildings.node[building]].price;
    let equipment: f64 = equipment::missing_spares(state, defs, building)
        .into_iter()
        .chain(equipment::missing_upgrade(state, defs, building))
        .map(|(good, amount)| amount * price[good])
        .sum();
    let weeks = defs.economy.industry.working_capital_weeks;
    weekly_cost(state, defs, roster, building) * weeks + equipment
}

/// Local owners; without any, those elsewhere in the country; without any, all free people here.
pub(super) fn owners(state: &State, defs: &Defs, roster: &Roster, node: NodeId) -> Vec<PopId> {
    let owns = |pop: &PopId| is_owner(state, defs, *pop);
    let local: Vec<_> = roster.pops[node].iter().copied().filter(owns).collect();
    if !local.is_empty() {
        return local;
    }
    let country = state.nodes.owner[node];
    let national: Vec<_> = state
        .pops
        .node
        .ids()
        .filter(|pop| country.is_some() && state.nodes.owner[state.pops.node[*pop]] == country)
        .filter(owns)
        .collect();
    if !national.is_empty() {
        return national;
    }
    let local = roster.pops[node].iter().copied();
    local.filter(|pop| !state.pops.enslaved[*pop]).collect()
}

/// Income is taxed by the state it is earned in.
pub(super) fn receive(
    state: &mut State,
    earned_at: NodeId,
    pop: PopId,
    pounds: f64,
    income: Income,
) {
    let tax = match state.governor(earned_at) {
        Some(country) => {
            let tax = pounds * state.countries.rates[country].income_tax;
            let source = Source::Pop(pop);
            state
                .countries
                .post(country, Posting::IncomeTax, source, tax);
            tax
        }
        None => 0.0,
    };
    state.pops.wealth[pop] += pounds - tax;
    let savings = &mut state.pops.savings[pop];
    *income.entry(savings) += pounds;
    savings.tax -= tax;
}
