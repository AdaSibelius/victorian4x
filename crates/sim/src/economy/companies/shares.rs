//! What a company is worth, and what those who own it put in and get out.

use defs::{BuildingId, Cause, CompanyId, Corporate, Defs, IdVec, PopId, Posting, Term};

use super::super::capital::{collect, savings};
use super::super::finance::{owners, pay_by_size, Income};
use super::super::orders::weekly_cost;
use super::super::roster::Roster;
use super::carriers;
use crate::explain::Sum;
use crate::government::business_terms;
use crate::state::{Source, State};

/// Pounds that a business has in cash and equipment, at the prices of its market.
pub(crate) fn value(state: &State, building: BuildingId) -> f64 {
    state.buildings.cash[building] + equipment(state, building)
}

fn equipment(state: &State, building: BuildingId) -> f64 {
    let price = &state.nodes.market[state.buildings.node[building]].price;
    let equipment = &state.buildings.equipment[building];
    let pounds = equipment.ids().map(|good| equipment[good] * price[good]);
    pounds.sum()
}

/// Pounds: what a company has at hand and set aside, and what its businesses have.
pub(crate) fn explain_worth(state: &State, company: CompanyId, out: Option<&mut Vec<Term>>) -> f64 {
    let companies = &state.companies;
    let sites = || companies.sites_of(company);
    let projects = companies.projects.iter();
    let ours = projects.filter(|(_, backer)| **backer == company);
    let purses = ours.filter_map(|(project, _)| {
        let (node, at) = state.find_project(*project)?;
        state.nodes.projects[node][at].purse
    });
    let mut sum = Sum::new(out);
    sum.add(
        Cause::Corporate(Corporate::CashAtHand),
        companies.cash[company],
    );
    sum.add(Cause::BuildingFunds, purses.sum());
    let cash = sites().map(|site| state.buildings.cash[site]);
    sum.add(Cause::Businesses, cash.sum());
    let equipment = sites().map(|site| equipment(state, site));
    sum.add(Cause::Corporate(Corporate::EquipmentValue), equipment.sum());
    sum.total()
}

/// Pounds below which so many shares become one that each is worth a pound again. Otherwise a company
/// that is rescued over and over would have more of them than a number can count.
const CHEAPEST_SHARE: f64 = 1e-6;

/// Sell new shares to these owners for `pounds`, no more than they have. Each share costs what the
/// old ones are worth, so nobody gains from it.
pub(in crate::economy) fn sell(
    state: &mut State,
    company: CompanyId,
    owners: &[PopId],
    pounds: f64,
) {
    let all = savings(state, owners);
    if all <= 0.0 || pounds <= 0.0 {
        return;
    }
    let worth = explain_worth(state, company, None);
    let sold: f64 = state.companies.shares[company].values().sum();
    let mut price = if worth > 0.0 { worth / sold } else { 1.0 };
    if price < CHEAPEST_SHARE {
        for shares in state.companies.shares[company].values_mut() {
            *shares *= price;
        }
        price = 1.0;
    }
    for pop in owners {
        let part = pounds * state.pops.wealth[*pop] / all;
        if part > 0.0 {
            let shares = &mut state.companies.shares[company];
            *shares.entry(state.pops.node[*pop]).or_default() += part / price;
        }
    }
    collect(state, owners, pounds, |savings| &mut savings.backing);
    state
        .companies
        .post(company, |accounts| &mut accounts.shares_sold, pounds);
}

/// Take from a company what it gives to a business or project of its own.
pub(in crate::economy) fn support(state: &mut State, company: CompanyId, pounds: f64) {
    state
        .companies
        .post(company, |accounts| &mut accounts.rescues, -pounds);
}

/// Pounds that every company needs in a week when all of its places are at work.
pub(super) fn weekly_costs(state: &State, defs: &Defs, roster: &Roster) -> IdVec<CompanyId, f64> {
    let mut costs = carriers::supply_costs(state);
    for (building, site) in &state.companies.sites {
        costs[site.company] += weekly_cost(state, defs, roster, *building);
    }
    costs
}

/// Beyond its reserve and what it saves for, a company pays out as much of its cash as a business
/// does.
pub(in crate::economy) fn pay_out(state: &mut State, defs: &Defs, roster: &Roster) {
    let costs = weekly_costs(state, defs, roster);
    for company in costs.ids() {
        let reserve = defs.companies.growth.reserve_weeks * costs[company];
        let spare = state.companies.cash[company] - reserve - state.companies.saving[company];
        if spare > 0.0 {
            let pounds = spare * defs.economy.industry.dividend_share;
            distribute(state, defs, roster, company, pounds);
        }
    }
}

/// The state gets its part if the law gives it one, and the owners of shares get the rest where they
/// live. The part of a place without anyone who could own something stays in the company.
pub(super) fn distribute(
    state: &mut State,
    defs: &Defs,
    roster: &Roster,
    company: CompanyId,
    pounds: f64,
) {
    let mut paid = 0.0;
    if let Some(country) = state.country_of(company) {
        let terms = business_terms(defs, state.countries.laws[country]);
        if terms.state_share > 0.0 {
            paid = pounds * terms.state_share;
            let source = Source::Company(company);
            let posting = Posting::StateDividends;
            state.countries.post(country, posting, source, paid);
        }
    }
    let private = pounds - paid;
    let shares = state.companies.shares[company].clone();
    let all: f64 = shares.values().sum();
    for (node, shares) in shares {
        let owners = owners(state, defs, roster, node);
        let people: f64 = owners.iter().map(|pop| state.pops.size[*pop]).sum();
        if people > 0.0 {
            let part = private * shares / all;
            pay_by_size(state, node, &owners, part, Income::Dividends);
            paid += part;
        }
    }
    state
        .companies
        .post(company, |accounts| &mut accounts.dividends, -paid);
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use defs::{CountryId, NodeId};

    use super::*;
    use crate::World;

    #[test]
    fn a_company_that_is_rescued_without_end_keeps_a_countable_number_of_shares() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../defs/tests/fixtures/valid");
        let defs = defs::load_defs(&data).expect("the fixture is valid");
        let mut world = World::new(Arc::new(defs), 42);
        let state = &mut world.state;
        let company = crate::state::Companies::carrier(CountryId(0));
        let (old, new) = (NodeId(2), state.pops.node[PopId(0)]);
        state.companies.shares[company] = [(old, 1.0)].into();
        for _ in 0..200 {
            // All but a trace of the money is lost before the next rescue.
            state.companies.cash[company] = 1e-3;
            state.pops.wealth[PopId(0)] = 1000.0;
            sell(state, company, &[PopId(0)], 999.0);
        }
        let shares = &state.companies.shares[company];
        let all: f64 = shares.values().sum();
        assert!(all.is_finite() && all > 0.0, "{all}");
        // The last buyers put in 999 of the 999.001 pounds that it is worth now.
        assert!(shares[&new] / all > 0.999_99, "{shares:?}");
    }
}
