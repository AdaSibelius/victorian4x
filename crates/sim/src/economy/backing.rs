//! What owners do with their savings: they keep the businesses of their country going, and pay for
//! new ones.

use defs::{BuildingId, CompanyId, CountryId, Defs, IdVec, NodeId, Work};

use super::capital::{collect, hand_out, owners, savings};
use super::is_public;
use super::orders::weekly_cost;
use super::roster::Roster;
use super::{companies, construction};
use crate::state::State;

/// Something that owners started and that ran out of money.
#[derive(Clone, Copy)]
enum Needy {
    Business(BuildingId),
    /// The first project at a node.
    Site(NodeId),
}

/// Without this, a business that cannot pay its next wages would never open again, and a project
/// whose goods became dearer would block its queue forever (ADR-055). Companies look after their own
/// first, and pay for further help with shares.
pub(super) fn rescue(state: &mut State, defs: &Defs, roster: &Roster) {
    let rules = &defs.livelihoods.owners;
    let mut missing: IdVec<CountryId, Vec<_>> = state
        .countries
        .treasury
        .iter()
        .map(|_| Vec::new())
        .collect();
    for building in state.buildings.node.ids() {
        if is_public(defs, state.buildings.method[building]) {
            continue;
        }
        let Some(country) = state.governor(state.buildings.node[building]) else {
            continue;
        };
        let cost = weekly_cost(state, defs, roster, building);
        let cash = state.buildings.cash[building];
        if cash < rules.rescue_below_weeks * cost {
            let pounds = rules.rescue_to_weeks * cost - cash;
            let needy = Needy::Business(building);
            let pounds = needy.after_company(state, pounds);
            missing[country].push((needy, pounds));
        }
    }
    for node in state.nodes.projects.ids() {
        let first = state.nodes.projects[node].first();
        let short = first.and_then(|project| {
            let needed = construction::cost_to_finish(state, defs, node, project);
            Some(needed - project.purse?)
        });
        let short = short.filter(|pounds| *pounds > 0.0);
        if let Some((pounds, country)) = short.zip(state.governor(node)) {
            let needy = Needy::Site(node);
            let pounds = needy.after_company(state, pounds);
            missing[country].push((needy, pounds));
        }
    }
    let owners = owners(state, defs);
    for (country, missing) in missing.ids().zip(missing.iter()) {
        let needed: f64 = missing.iter().map(|(_, pounds)| pounds).sum();
        let most = rules.rescue_share * savings(state, &owners[country]);
        let given = needed.min(most);
        if given <= 0.0 {
            continue;
        }
        for (needy, pounds) in missing {
            let pounds = pounds * given / needed;
            match needy.company(state) {
                Some(company) => {
                    companies::sell(state, company, &owners[country], pounds);
                    companies::support(state, company, pounds);
                }
                None => collect(state, &owners[country], pounds, |savings| {
                    &mut savings.backing
                }),
            }
            needy.receive(state, pounds);
        }
    }
}

impl Needy {
    fn company(self, state: &State) -> Option<CompanyId> {
        let companies = &state.companies;
        match self {
            Self::Business(building) => companies.sites.get(&building).map(|site| site.company),
            Self::Site(node) => {
                let project = state.nodes.projects[node].first()?;
                companies.projects.get(&project.id).copied()
            }
        }
    }

    fn receive(self, state: &mut State, pounds: f64) {
        match self {
            Self::Business(building) => {
                state.buildings.cash[building] += pounds;
                if let Some(site) = state.companies.sites.get_mut(&building) {
                    // Aid is no profit.
                    site.cash_before += pounds;
                }
            }
            Self::Site(node) => {
                let first = state.nodes.projects[node].first_mut();
                let purse = first.and_then(|project| project.purse.as_mut());
                *purse.expect("only private projects need owners") += pounds;
            }
        }
    }

    /// What it still misses after its company gave what it can.
    fn after_company(self, state: &mut State, pounds: f64) -> f64 {
        let Some(company) = self.company(state) else {
            return pounds;
        };
        let given = pounds.min(state.companies.cash[company]).max(0.0);
        companies::support(state, company, given);
        self.receive(state, given);
        pounds - given
    }
}

/// Pounds that the owners of a country would put into one new project.
pub(crate) fn investable(state: &State, defs: &Defs, country: CountryId) -> f64 {
    let share = defs.livelihoods.owners.investment_share;
    share * savings(state, &owners(state, defs)[country])
}

/// Queue a project for which the owners of a country set `pounds` aside. `pounds` are investable.
pub(crate) fn build_privately(
    state: &mut State,
    defs: &Defs,
    country: CountryId,
    (node, work): (NodeId, Work),
    pounds: f64,
) {
    let owners = owners(state, defs);
    collect(state, &owners[country], pounds, |savings| {
        &mut savings.backing
    });
    construction::queue(state, defs, node, work, Some(pounds));
}

/// What a project given up did not spend goes to the owners in the country, and without any to those
/// who live there.
pub(super) fn give_back(state: &mut State, defs: &Defs, node: NodeId, pounds: f64) {
    let everywhere = owners(state, defs);
    let country = state.nodes.owner[node];
    let mut receivers = country.map_or_else(Vec::new, |country| everywhere[country].clone());
    if savings(state, &receivers) <= 0.0 {
        receivers = state.pops_at(node).collect();
    }
    hand_out(state, &receivers, pounds, |savings| &mut savings.backing);
}
