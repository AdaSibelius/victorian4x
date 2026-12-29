//! What people live on whom no building hired: the pay of the state, work for their neighbors, or a
//! plot of their own.

use defs::{Defs, IdVec, NodeId, PopId, Posting, ProfessionId};

use super::finance::{receive, Income};
use super::labor::workers;
use super::orders::beyond_savings;
use super::roster::Roster;
use super::settlement::spend;
use crate::forces;
use crate::state::{Livings, Source, State};

impl Livings {
    pub(super) fn total(&self) -> f64 {
        self.office + self.army + self.service + self.land
    }
}

/// Once a week, after buildings paid their staff. States choose first, then neighbors, and whoever
/// is left goes to the plots.
pub(super) fn find(state: &mut State, defs: &Defs, roster: &Roster) {
    state.pops.livings.fill(Livings::default());
    serve_the_state(state, defs, roster);
    for node in state.nodes.owner.ids() {
        work_for_neighbors(state, defs, roster, node);
        settle_on_plots(state, defs, roster, node);
    }
}

pub(super) fn is_owner(state: &State, defs: &Defs, pop: PopId) -> bool {
    let owners = &defs.economy.population.owners;
    owners.contains(&state.pops.profession[pop])
}

/// Workers of a pop without any living yet. Owners look for none.
pub(super) fn idle(state: &State, defs: &Defs, pop: PopId) -> f64 {
    if is_owner(state, defs, pop) {
        return 0.0;
    }
    let busy = state.pops.employed[pop] + state.pops.livings[pop].total();
    (workers(state, defs, pop) - busy).max(0.0)
}

/// Share of its basic needs that a pop provides for itself, by those who had a plot last week.
pub(super) fn own_harvest(state: &State, defs: &Defs, pop: PopId) -> f64 {
    let (land, workers) = (state.pops.livings[pop].land, workers(state, defs, pop));
    if land <= 0.0 || workers <= 0.0 {
        return 0.0;
    }
    defs.livelihoods.land.share_of_needs * (land / workers).min(1.0)
}

/// Officials for the people a state governs, and the men of its garrisons and armies, who come from
/// everywhere in the country. A state pays them from what it has, never on credit, and dismisses those it cannot
/// pay.
fn serve_the_state(state: &mut State, defs: &Defs, roster: &Roster) {
    let (officials, soldiers) = (&defs.livelihoods.officials, &defs.livelihoods.soldiers);
    let people = |pops: &Vec<PopId>| pops.iter().map(|pop| state.pops.size[*pop]).sum();
    let people: IdVec<NodeId, f64> = roster.pops.iter().map(people).collect();
    let mut governed: IdVec<_, _> = state
        .countries
        .treasury
        .iter()
        .map(|_| Vec::new())
        .collect();
    for node in state.nodes.owner.ids() {
        if let Some(country) = state.governor(node) {
            governed[country].push(node);
        }
    }
    let armies = forces::soldiers(state, defs);
    for country in armies.ids() {
        let all: f64 = governed[country].iter().map(|node| people[*node]).sum();
        let garrison = soldiers.garrison_per_thousand * all / 1000.0;
        let armed = armies[country].max(garrison);
        let mut staff = Vec::new();
        for &node in governed[country].iter().filter(|node| people[**node] > 0.0) {
            let wanted = officials.per_thousand * people[node] / 1000.0;
            let appointed = appoint(state, defs, roster, node, &officials.professions, wanted);
            for (pop, workers) in appointed {
                state.pops.livings[pop].office += workers;
                let pounds = workers * state.pops.wage[pop];
                staff.push((pop, Posting::OfficialPay, pounds));
            }
            let wanted = armed * people[node] / all;
            let recruited = appoint(state, defs, roster, node, &soldiers.professions, wanted);
            for (pop, workers) in recruited {
                state.pops.livings[pop].army += workers;
                let pounds = workers * state.pops.wage[pop] * soldiers.pay;
                staff.push((pop, Posting::SoldierPay, pounds));
            }
        }
        let bill: f64 = staff.iter().map(|(_, _, pounds)| pounds).sum();
        let funds = state.countries.treasury[country].max(0.0);
        let kept = if bill > funds { funds / bill } else { 1.0 };
        for (pop, posting, pounds) in staff {
            let livings = &mut state.pops.livings[pop];
            match posting {
                Posting::OfficialPay => livings.office *= kept,
                _ => livings.army *= kept,
            }
            let (source, pounds) = (Source::Pop(pop), pounds * kept);
            state.countries.post(country, posting, source, -pounds);
            receive(state, state.pops.node[pop], pop, pounds, Income::StatePay);
        }
    }
}

/// Up to so many workers at a node, from one profession after the other.
fn appoint(
    state: &State,
    defs: &Defs,
    roster: &Roster,
    node: NodeId,
    professions: &[ProfessionId],
    wanted: f64,
) -> Vec<(PopId, f64)> {
    let mut wanted = wanted;
    let mut appointed = Vec::new();
    for profession in professions {
        let Some(pop) = roster.pop_of.get(&(node, *profession)) else {
            continue;
        };
        let workers = idle(state, defs, *pop).min(wanted);
        if workers > 0.0 {
            wanted -= workers;
            appointed.push((*pop, workers));
        }
    }
    appointed
}

/// Whoever has money to spare pays for repairs, errands, and housework. Everyone without a living
/// gets the same share of it, at their usual wage.
fn work_for_neighbors(state: &mut State, defs: &Defs, roster: &Roster, node: NodeId) {
    let spending = defs.livelihoods.service.spending;
    let pops = roster.pops[node].iter();
    let offers: Vec<_> = pops
        .clone()
        .map(|pop| (*pop, spending * beyond_savings(state, defs, *pop)))
        .collect();
    let staff: Vec<_> = pops.map(|pop| (*pop, idle(state, defs, *pop))).collect();
    let offered: f64 = offers.iter().map(|(_, pounds)| pounds).sum();
    let wages = staff.iter().map(|(pop, idle)| idle * state.pops.wage[*pop]);
    let wages: f64 = wages.sum();
    if offered <= 0.0 || wages <= 0.0 {
        return;
    }
    let paid = offered.min(wages);
    for (pop, pounds) in offers {
        let pounds = pounds * paid / offered;
        spend(&mut state.pops.wealth[pop], pounds);
        state.pops.savings[pop].services_bought -= pounds;
    }
    for (pop, idle) in staff.into_iter().filter(|(_, idle)| *idle > 0.0) {
        let workers = idle * paid / wages;
        state.pops.livings[pop].service += workers;
        let pounds = workers * state.pops.wage[pop];
        receive(state, node, pop, pounds, Income::Service);
    }
}

/// There are only so many plots at a node. Everyone still idle has the same chance of one.
fn settle_on_plots(state: &mut State, defs: &Defs, roster: &Roster, node: NodeId) {
    let plots = f64::from(defs.scenario.nodes[node].plots);
    let pops = roster.pops[node].iter();
    let idle: Vec<_> = pops.map(|pop| (*pop, idle(state, defs, *pop))).collect();
    let all: f64 = idle.iter().map(|(_, idle)| idle).sum();
    if all > 0.0 {
        let share = (plots / all).min(1.0);
        for (pop, idle) in idle {
            state.pops.livings[pop].land = idle * share;
        }
    }
}
