//! Plots: who lives on them, on what terms, and who receives the rent (ADR-059).

use defs::{CountryId, Defs, IdVec, Livelihood, NodeId, PopId};

use super::basket_cost;
use super::finance::{pay_by_size, Income};
use super::labor::workers;
use super::livings::idle;
use super::roster::Roster;
use super::settlement::spend;
use crate::government::land_terms;
use crate::state::State;

/// The share of what a plot at a node yields that is owed as rent, and whether people are bound to
/// it. Where no country governs, nobody claims either.
pub(super) fn terms(state: &State, defs: &Defs, node: NodeId) -> (f64, bool) {
    let country = state.governor(node);
    country.map_or((0.0, false), |country| {
        land_terms(defs, state.countries.laws[country])
    })
}

/// What living on a plot at a node is called.
pub(super) fn living(state: &State, defs: &Defs, node: NodeId) -> Livelihood {
    match terms(state, defs, node) {
        (_, true) => Livelihood::Serfdom,
        (rent, false) if rent > 0.0 => Livelihood::Rented,
        _ => Livelihood::Land,
    }
}

/// Workers of a pop who cannot leave their plot.
pub(super) fn serfs(state: &State, defs: &Defs, pop: PopId) -> f64 {
    if terms(state, defs, state.pops.node[pop]).1 {
        state.pops.livings[pop].land.min(workers(state, defs, pop))
    } else {
        0.0
    }
}

/// Workers of a pop who can take a job, move, or learn another trade.
pub(super) fn at_liberty(state: &State, defs: &Defs, pop: PopId) -> f64 {
    workers(state, defs, pop) - serfs(state, defs, pop)
}

/// Share of its basic needs that a pop provides for itself, by those who had a plot last week.
pub(super) fn own_harvest(state: &State, defs: &Defs, pop: PopId) -> f64 {
    let (land, workers) = (state.pops.livings[pop].land, workers(state, defs, pop));
    if land <= 0.0 || workers <= 0.0 {
        return 0.0;
    }
    defs.livelihoods.land.share_of_needs * (land / workers).min(1.0)
}

/// Those who live off the land take its plots before anybody offers them other work.
pub(super) fn settle_farmers(state: &mut State, defs: &Defs, roster: &Roster, node: NodeId) {
    let farmers = &defs.livelihoods.land.professions;
    let farmers = farmers.iter().map(|profession| (node, *profession));
    let farmers: Vec<PopId> = farmers
        .filter_map(|trade| roster.pop_of.get(&trade).copied())
        .collect();
    settle(state, defs, roster, node, &farmers);
}

/// Everyone who is still without a living has the same chance of a plot that is left.
pub(super) fn settle_the_rest(state: &mut State, defs: &Defs, roster: &Roster, node: NodeId) {
    settle(state, defs, roster, node, &roster.pops[node]);
}

fn settle(state: &mut State, defs: &Defs, roster: &Roster, node: NodeId, pops: &[PopId]) {
    let taken = roster.pops[node]
        .iter()
        .map(|pop| state.pops.livings[*pop].land);
    let left = f64::from(defs.scenario.nodes[node].plots) - taken.sum::<f64>();
    let pops = pops.iter();
    let idle: Vec<_> = pops.map(|pop| (*pop, idle(state, defs, *pop))).collect();
    let all: f64 = idle.iter().map(|(_, idle)| idle).sum();
    if all > 0.0 && left > 0.0 {
        let share = (left / all).min(1.0);
        for (pop, idle) in idle {
            state.pops.livings[pop].land += idle * share;
        }
    }
}

/// Pounds a week that the plots of a pop yield, at last week's prices.
pub(super) fn yields(state: &State, defs: &Defs, pop: PopId) -> f64 {
    let needs = &defs.professions[state.pops.profession[pop]].basic_needs;
    let price = &state.nodes.market[state.pops.node[pop]].price;
    let people = state.pops.livings[pop].land / defs.economy.labor.workforce_share;
    defs.livelihoods.land.share_of_needs * people * basket_cost(needs, price) / 1000.0
}

/// Whoever has a plot owes a share of what it yields, at most what they have. Without landlords in the country, nobody collects it.
pub(super) fn pay_rent(
    state: &mut State,
    defs: &Defs,
    roster: &Roster,
    landlords: &Landlords,
    node: NodeId,
) {
    let (rent, _) = terms(state, defs, node);
    if rent <= 0.0 {
        return;
    }
    let landlords = landlords.of(state, node);
    if landlords.is_empty() {
        return;
    }
    let mut collected = 0.0;
    for pop in roster.pops[node].iter().copied() {
        let paid = (rent * yields(state, defs, pop)).min(state.pops.wealth[pop]);
        if paid > 0.0 {
            spend(&mut state.pops.wealth[pop], paid);
            state.pops.savings[pop].rent -= paid;
            collected += paid;
        }
    }
    if collected > 0.0 {
        pay_by_size(state, node, &landlords, collected, Income::Rent);
    }
}

/// Who receives rent in every country.
pub(super) struct Landlords(IdVec<CountryId, Vec<PopId>>);

impl Landlords {
    pub(super) fn new(state: &State, defs: &Defs) -> Self {
        let pops = &state.pops;
        let mut landlords = Self(state.countries.laws.iter().map(|_| Vec::new()).collect());
        let professions = &defs.livelihoods.land.landlords;
        let is_landlord = |pop: &PopId| {
            professions.contains(&pops.profession[*pop])
                && !pops.enslaved[*pop]
                && pops.size[*pop] > 0.0
        };
        for pop in pops.node.ids().filter(is_landlord) {
            if let Some(country) = state.nodes.owner[pops.node[pop]] {
                landlords.0[country].push(pop);
            }
        }
        landlords
    }

    /// Those of the node, or else those of its country.
    pub(super) fn of(&self, state: &State, node: NodeId) -> Vec<PopId> {
        let Some(country) = state.nodes.owner[node] else {
            return Vec::new();
        };
        let all = self.0[country].iter().copied();
        let local: Vec<PopId> = all.filter(|pop| state.pops.node[*pop] == node).collect();
        if local.is_empty() {
            self.0[country].clone()
        } else {
            local
        }
    }
}
