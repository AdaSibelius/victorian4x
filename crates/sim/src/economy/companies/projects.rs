//! What companies build, and how they pay for it.

use defs::{BuildingId, CompanyId, Defs, NodeId, Posting, ProjectId, Work};

use super::super::roster::Roster;
use super::super::{backing, capital, construction};
use super::shares::{sell, weekly_costs};
use crate::state::{Accounts, Site, Source, State};

fn expansion(accounts: &mut Accounts) -> &mut f64 {
    &mut accounts.expansion
}

/// Whether a company could pay so many pounds from its cash and by selling shares.
pub(crate) fn can_raise(state: &State, defs: &Defs, company: CompanyId, pounds: f64) -> bool {
    let country = state.country_of(company);
    let owners = country.map_or(0.0, |country| backing::investable(state, defs, country));
    state.companies.cash[company] + owners >= pounds
}

/// Sell shares to the owners of the country of a company for so many pounds.
pub(super) fn raise(state: &mut State, defs: &Defs, company: CompanyId, pounds: f64) {
    if let Some(country) = state.country_of(company) {
        let owners = &capital::owners(state, defs)[country];
        let pounds = pounds.min(capital::savings(state, owners));
        sell(state, company, owners, pounds);
    }
}

/// Make sure that a company has so many pounds beyond its reserve: from its own cash, and by selling
/// shares unless it is a carrier. If that is not enough, it saves for it.
pub(crate) fn pay_for(
    state: &mut State,
    defs: &Defs,
    roster: &Roster,
    company: CompanyId,
    pounds: f64,
) -> bool {
    let costs = weekly_costs(state, defs, roster)[company];
    let reserve = defs.companies.growth.reserve_weeks * costs;
    let own = (state.companies.cash[company] - reserve).max(0.0);
    let missing = pounds - own;
    if missing > 0.0 {
        let sells = state.companies.industry[company].is_some();
        let country = state.country_of(company).filter(|_| sells);
        let most = country.map_or(0.0, |country| backing::investable(state, defs, country));
        if missing > most {
            state.companies.saving[company] = pounds;
            return false;
        }
        raise(state, defs, company, missing);
    }
    state.companies.saving[company] = 0.0;
    true
}

/// Queue a project that costs `pounds`. The state pays a part of them if it subsidizes companies, and
/// the company has the rest.
pub(crate) fn start(
    state: &mut State,
    defs: &Defs,
    company: CompanyId,
    (node, work): (NodeId, Work),
    pounds: f64,
) {
    let mut subsidy = 0.0;
    if let Some(country) = state.country_of(company) {
        subsidy = pounds * state.countries.rates[country].subsidy;
        subsidy = subsidy.min(state.countries.treasury[country]).max(0.0);
        if subsidy > 0.0 {
            let source = Source::Company(company);
            let posting = Posting::Subsidies;
            state.countries.post(country, posting, source, -subsidy);
        }
    }
    let own = (pounds - subsidy).min(state.companies.cash[company]);
    state.companies.post(company, expansion, -own);
    let id = ProjectId(state.nodes.projects_queued);
    construction::queue(state, defs, node, work, Some(own + subsidy));
    state.companies.projects.insert(id, company);
}

/// What a project did not spend belongs to the business it opened or enlarged. If that is not the
/// company's own, because somebody else was faster, the company gets the money back.
pub(in crate::economy) fn finish_building(
    state: &mut State,
    company: CompanyId,
    (building, is_new): (BuildingId, bool),
    pounds: f64,
) {
    if is_new {
        let site = Site::new(company, 0.0);
        state.companies.sites.insert(building, site);
    }
    match state.companies.sites.get_mut(&building) {
        Some(site) if site.company == company => {
            state.buildings.cash[building] += pounds;
            site.cash_before += pounds;
        }
        _ => state.companies.post(company, expansion, pounds),
    }
}

pub(in crate::economy) fn finish_link(state: &mut State, company: CompanyId, pounds: f64) {
    state.companies.post(company, expansion, pounds);
}

/// The company behind a project given up, if there is one, gets back what it had set aside.
pub(in crate::economy) fn give_back(state: &mut State, project: ProjectId, pounds: f64) -> bool {
    let company = state.companies.projects.remove(&project);
    if let Some(company) = company {
        state.companies.post(company, expansion, pounds);
    }
    company.is_some()
}
