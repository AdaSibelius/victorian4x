//! The businesses of a company: how it comes by them, what they earn, and when it gives them up.

use std::collections::BTreeMap;

use defs::{BuildingId, CompanyId, Defs, IdVec};

use super::super::basket_cost;
use super::super::capital::hand_out;
use super::super::finance::owners;
use super::super::orders::weekly_cost;
use super::super::roster::Roster;
use super::shares::{distribute, value};
use crate::state::{Site, State};

/// Pounds that a business sells for in a week at today's prices, less what it pays for inputs and
/// wages, with the staff it had last.
pub(crate) fn earning(state: &State, defs: &Defs, roster: &Roster, building: BuildingId) -> f64 {
    let buildings = &state.buildings;
    let Some(run) = &buildings.last_run[building] else {
        return 0.0;
    };
    let price = &state.nodes.market[buildings.node[building]].price;
    let outputs = &defs.methods[buildings.method[building]].outputs;
    let sales = f64::from(buildings.level[building]) * basket_cost(outputs, price);
    run.staffing * (sales - weekly_cost(state, defs, roster, building))
}

/// Pounds that local owners want for a business: what it has, and what it would earn in some time.
pub(crate) fn asking_price(
    state: &State,
    defs: &Defs,
    roster: &Roster,
    building: BuildingId,
) -> f64 {
    let weeks = defs.companies.growth.premium_weeks;
    value(state, building) + weeks * earning(state, defs, roster, building).max(0.0)
}

/// The owners of a business make it a company: a share for each pound it is worth.
pub(crate) fn found(state: &mut State, defs: &Defs, building: BuildingId) {
    let industry = defs
        .companies
        .industry_of(state.buildings.building_type[building]);
    let home = state.buildings.node[building];
    let worth = value(state, building).max(1.0);
    let shares = BTreeMap::from([(home, worth)]);
    let companies = &mut state.companies;
    let mut ids = companies.home.ids();
    let closed = ids.find(|id| {
        companies.home[*id] == home && companies.industry[*id] == industry && industry.is_some()
    });
    let company = match closed {
        Some(company) => {
            companies.shares[company] = shares;
            company
        }
        None => companies.add(home, industry, shares),
    };
    let cash = state.buildings.cash[building];
    companies.sites.insert(building, Site::new(company, cash));
}

/// Buy a business from its owners for pounds that the company has.
pub(crate) fn take_over(
    state: &mut State,
    defs: &Defs,
    roster: &Roster,
    company: CompanyId,
    building: BuildingId,
    pounds: f64,
) {
    let sellers = owners(state, defs, roster, state.buildings.node[building]);
    hand_out(state, &sellers, pounds, |savings| &mut savings.backing);
    state
        .companies
        .post(company, |accounts| &mut accounts.takeovers, -pounds);
    let site = Site::new(company, state.buildings.cash[building]);
    state.companies.sites.insert(building, site);
}

/// What each business makes on top of its usual output because its company has others like it, as a
/// share.
pub(in crate::economy) fn skill(state: &State, defs: &Defs) -> BTreeMap<BuildingId, f64> {
    let rules = &defs.companies.growth;
    let mut count: IdVec<CompanyId, f64> = state.companies.home.iter().map(|_| 0.0).collect();
    for site in state.companies.sites.values() {
        count[site.company] += 1.0;
    }
    let sites = state.companies.sites.iter();
    let skill = sites.map(|(building, site)| {
        let others = count[site.company] - 1.0;
        (
            *building,
            (rules.bonus_per_site * others).min(rules.most_bonus),
        )
    });
    skill.filter(|(_, skill)| *skill > 0.0).collect()
}

/// Before a week begins, places that lost money for too long shrink. The last level goes to local
/// owners, and a company without any place left closes.
pub(in crate::economy) fn open_week(state: &mut State, defs: &Defs, roster: &Roster) {
    let patience = defs.companies.growth.losing_weeks;
    let sites = state.companies.sites.iter_mut();
    let losing = sites.filter(|(_, site)| site.losing_weeks >= patience);
    let losing: Vec<BuildingId> = losing
        .map(|(building, site)| {
            site.losing_weeks = 0;
            *building
        })
        .collect();
    state.companies.open_accounts();
    for building in losing {
        if state.buildings.level[building] > 1 {
            state.buildings.level[building] -= 1;
        } else {
            state.companies.sites.remove(&building);
        }
    }
    for company in state.companies.home.ids() {
        let companies = &state.companies;
        let is_idle = companies.industry[company].is_some()
            && companies.is_open(company)
            && companies.sites_of(company).next().is_none()
            && !companies.projects.values().any(|backer| *backer == company);
        if is_idle {
            distribute(state, defs, roster, company, state.companies.cash[company]);
            state.companies.shares[company].clear();
            state.companies.saving[company] = 0.0;
        }
    }
    for site in state.companies.sites.values_mut() {
        (site.passed_on, site.profit_tax) = (0.0, 0.0);
    }
    for supply in state.companies.supplies.values_mut() {
        supply.used = 0.0;
    }
}

/// What a business took in since last week, before it passes anything on.
pub(in crate::economy) fn record_earnings(state: &mut State, defs: &Defs, building: BuildingId) {
    let weeks = defs.companies.growth.average_weeks;
    let cash = state.buildings.cash[building];
    if let Some(site) = state.companies.sites.get_mut(&building) {
        site.earnings += (cash - site.cash_before - site.earnings) / weeks;
        site.losing_weeks = if site.earnings < 0.0 {
            site.losing_weeks + 1
        } else {
            0
        };
    }
}

pub(in crate::economy) fn close_week(state: &mut State) {
    for (building, site) in &mut state.companies.sites {
        site.cash_before = state.buildings.cash[*building];
    }
}
