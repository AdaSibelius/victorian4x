//! What owners do with their savings: they keep the businesses of their country going, and pay for
//! new ones.

use defs::{BuildingId, CountryId, Defs, IdVec, NodeId, PopId, Work};

use super::construction;
use super::is_public;
use super::livings::is_owner;
use super::orders::weekly_cost;
use super::roster::Roster;
use crate::state::State;

/// The owners of every country.
fn owners(state: &State, defs: &Defs) -> IdVec<CountryId, Vec<PopId>> {
    let mut owners: IdVec<_, _> = state
        .countries
        .treasury
        .iter()
        .map(|_| Vec::new())
        .collect();
    for pop in state
        .pops
        .node
        .ids()
        .filter(|pop| is_owner(state, defs, *pop))
    {
        if let Some(country) = state.nodes.owner[state.pops.node[pop]] {
            owners[country].push(pop);
        }
    }
    owners
}

fn savings(state: &State, owners: &[PopId]) -> f64 {
    owners.iter().map(|pop| state.pops.wealth[*pop]).sum()
}

/// Take `pounds`, no more than they have, from owners by what each of them has.
fn collect(state: &mut State, owners: &[PopId], pounds: f64) {
    let all = savings(state, owners);
    if all <= 0.0 {
        return;
    }
    for pop in owners {
        let part = state.pops.wealth[*pop] * pounds / all;
        state.pops.wealth[*pop] -= part;
        state.pops.savings[*pop].backing -= part;
    }
}

/// Something that owners started and that ran out of money.
#[derive(Clone, Copy)]
enum Needy {
    Business(BuildingId),
    /// The first project at a node.
    Site(NodeId),
}

/// Without this, a business that cannot pay its next wages would never open again, and a project
/// whose goods became dearer would block its queue forever (ADR-055).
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
            missing[country].push((Needy::Business(building), pounds));
        }
    }
    for node in state.nodes.projects.ids() {
        let first = state.nodes.projects[node].first();
        let private = first.and_then(|project| Some((project, project.purse?)));
        if let Some(((project, purse), country)) = private.zip(state.governor(node)) {
            let short = construction::cost_to_finish(state, defs, node, project) - purse;
            if short > 0.0 {
                missing[country].push((Needy::Site(node), short));
            }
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
        collect(state, &owners[country], given);
        for (needy, pounds) in missing {
            let pounds = pounds * given / needed;
            match *needy {
                Needy::Business(building) => state.buildings.cash[building] += pounds,
                Needy::Site(node) => {
                    let purse = state.nodes.projects[node]
                        .first_mut()
                        .and_then(|project| project.purse.as_mut());
                    *purse.expect("it was there above") += pounds;
                }
            }
        }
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
    collect(state, &owners[country], pounds);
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
    let people: f64 = receivers.iter().map(|pop| state.pops.size[*pop]).sum();
    for pop in receivers {
        let part = pounds * state.pops.size[pop] / people;
        state.pops.wealth[pop] += part;
        state.pops.savings[pop].backing += part;
    }
}
