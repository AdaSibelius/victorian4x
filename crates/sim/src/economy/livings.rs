//! What people live on whom no building hired: a plot, work on links and building sites, the pay of
//! the state, or work for their neighbors.

use defs::{Defs, IdVec, LinkId, NodeId, PopId, Posting, ProfessionId};

use super::finance::{receive, Income};
use super::labor::workers;
use super::orders::beyond_savings;
use super::roster::Roster;
use super::settlement::spend;
use super::{bondage, crews, land, taxes};
use crate::forces;
use crate::state::{Livings, Source, State};

impl Livings {
    pub(super) fn total(&self) -> f64 {
        self.office
            + self.school
            + self.army
            + self.service
            + self.land
            + self.transport
            + self.building
    }
}

/// Once a week, after buildings paid their staff and links `earned` their freight. Serfs stay where
/// they are and farmers go to the plots. Links, building sites, states, and neighbors then choose in
/// this order, and whoever is left takes the plots that are.
pub(super) fn find(state: &mut State, defs: &Defs, roster: &Roster, earned: &IdVec<LinkId, f64>) {
    let stay = |pop| Livings {
        land: land::serfs(state, defs, pop),
        ..Livings::default()
    };
    state.pops.livings = state.pops.node.ids().map(stay).collect();
    for node in state.nodes.owner.ids() {
        land::settle_farmers(state, defs, roster, node);
    }
    crews::move_goods(state, defs, roster, earned);
    crews::build(state, defs, roster);
    serve_the_state(state, defs, roster);
    let landlords = land::Landlords::new(state, defs);
    for node in state.nodes.owner.ids() {
        work_for_neighbors(state, defs, roster, node);
        land::settle_the_rest(state, defs, roster, node);
        taxes::tax_land(state, defs, roster, &landlords, node);
        land::pay_rent(state, defs, roster, &landlords, node);
    }
    bondage::keep_the_others(state, defs, roster);
}

pub(super) fn is_owner(state: &State, defs: &Defs, pop: PopId) -> bool {
    let owners = &defs.economy.population.owners;
    owners.contains(&state.pops.profession[pop]) && !state.pops.enslaved[pop]
}

/// Workers of a pop without any living yet. Owners look for none, and enslaved people cannot.
pub(super) fn idle(state: &State, defs: &Defs, pop: PopId) -> f64 {
    if is_owner(state, defs, pop) || state.pops.enslaved[pop] {
        return 0.0;
    }
    let busy = state.pops.employed[pop] + state.pops.livings[pop].total();
    (workers(state, defs, pop) - busy).max(0.0)
}

/// Officials and teachers for the people a state governs, and the men of its garrisons and armies, who come from
/// everywhere in the country. A state pays them from what it has, never on credit, and dismisses
/// those it cannot pay.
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
        let teachers = state.countries.rates[country].schools;
        let mut staff = Vec::new();
        for &node in governed[country].iter().filter(|node| people[**node] > 0.0) {
            for (posting, per_thousand) in [
                (Posting::OfficialPay, officials.per_thousand),
                (Posting::Schools, teachers),
            ] {
                let wanted = per_thousand * people[node] / 1000.0;
                let appointed = appoint(state, defs, roster, node, &officials.professions, wanted);
                for (pop, workers) in appointed {
                    *serving(state, pop, posting) += workers;
                    staff.push((pop, posting, workers * state.pops.wage[pop]));
                }
            }
            let wanted = armed * people[node] / all;
            let recruited = appoint(state, defs, roster, node, &soldiers.professions, wanted);
            for (pop, workers) in recruited {
                *serving(state, pop, Posting::SoldierPay) += workers;
                let pounds = workers * state.pops.wage[pop] * soldiers.pay;
                staff.push((pop, Posting::SoldierPay, pounds));
            }
        }
        let bill: f64 = staff.iter().map(|(_, _, pounds)| pounds).sum();
        let funds = state.countries.treasury[country].max(0.0);
        let kept = if bill > funds { funds / bill } else { 1.0 };
        for (pop, posting, pounds) in staff {
            *serving(state, pop, posting) *= kept;
            let (source, pounds) = (Source::Pop(pop), pounds * kept);
            state.countries.post(country, posting, source, -pounds);
            receive(state, state.pops.node[pop], pop, pounds, Income::StatePay);
        }
    }
}

/// Workers of a pop whom the state pays for one kind of service.
fn serving(state: &mut State, pop: PopId, posting: Posting) -> &mut f64 {
    let livings = &mut state.pops.livings[pop];
    match posting {
        Posting::OfficialPay => &mut livings.office,
        Posting::Schools => &mut livings.school,
        _ => &mut livings.army,
    }
}

/// Up to so many workers at a node, from one profession after the other.
pub(super) fn appoint(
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
