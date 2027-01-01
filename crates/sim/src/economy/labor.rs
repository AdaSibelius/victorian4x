//! Jobs, hiring, and wages.

use std::collections::BTreeMap;

use defs::{BuildingId, Cause, CountryId, Defs, IdVec, NodeId, PopId, ProfessionId, Term};

use super::bondage::cost_of;
use super::companies::Holdings;
use super::land::at_liberty;
use super::roster::Roster;
use super::{basket_cost, equipment, is_public, production};
use crate::explain::Sum;
use crate::state::{State, Unpaid};

/// The staff hired for one week, to be paid at its end.
pub(super) struct Payroll {
    /// Share of each building's jobs that is filled.
    pub(super) staffing: IdVec<BuildingId, f64>,
    pub(super) wages: Vec<Wages>,
    /// Pounds each building owes its staff.
    pub(super) due: IdVec<BuildingId, f64>,
    /// Pounds each state owes the staff of its public buildings.
    pub(super) public_due: IdVec<CountryId, f64>,
}

pub(super) struct Wages {
    pub(super) building: BuildingId,
    pub(super) pop: PopId,
    pub(super) workers: f64,
    pub(super) pounds: f64,
}

/// Buildings hire toward the staff they can use, limited by local workers and by the money
/// at hand, so wages can always be paid.
pub(super) fn hire(state: &mut State, defs: &Defs, roster: &Roster) -> Payroll {
    let holdings = Holdings::new(state, defs);
    let wanted: IdVec<BuildingId, f64> = state
        .buildings
        .node
        .ids()
        .map(|building| wanted_staffing(state, defs, &holdings, building))
        .collect();
    count_jobs(state, defs, roster, &wanted);

    let mut payroll = Payroll {
        staffing: IdVec::default(),
        wages: Vec::new(),
        due: IdVec::default(),
        public_due: state.countries.treasury.iter().map(|_| 0.0).collect(),
    };
    for building in state.buildings.node.ids() {
        let node = state.buildings.node[building];
        let mut staff = Vec::new();
        let mut available: f64 = 1.0;
        for (profession, workers) in staff_of(state, defs, building) {
            let hands = hands(state, defs, roster, (node, profession));
            available = available.min(hands.available);
            let pops = hands.pops.into_iter();
            staff.extend(pops.map(|(pop, share)| (pop, workers * share)));
        }
        let wages = staff
            .iter()
            .map(|(pop, workers)| workers * cost_of(state, defs, *pop));
        let full_cost: f64 = wages.sum();
        let (public, owner) = funding(state, defs, building);
        let funds = match (public, owner) {
            (true, Some(country)) => state_funds(state, country, &payroll),
            (true, None) => 0.0,
            (false, _) => state.buildings.cash[building],
        };
        let mut staffing = wanted[building] * available;
        if full_cost * staffing > funds {
            staffing = funds / full_cost;
        }
        for (pop, workers) in staff {
            let workers = workers * staffing;
            state.pops.employed[pop] += workers;
            payroll.wages.push(Wages {
                building,
                pop,
                workers,
                pounds: workers * cost_of(state, defs, pop),
            });
        }
        if let (true, Some(country)) = (public, owner) {
            payroll.public_due[country] += full_cost * staffing;
        }
        payroll.due.push(full_cost * staffing);
        payroll.staffing.push(staffing);
    }
    payroll
}

/// Whether the state runs a building, and which one.
pub(super) fn funding(
    state: &State,
    defs: &Defs,
    building: BuildingId,
) -> (bool, Option<CountryId>) {
    (
        is_public(defs, state.buildings.method[building]),
        state.governor(state.buildings.node[building]),
    )
}

/// Pounds a state can still spend this week, after wages owed.
pub(super) fn state_funds(state: &State, country: CountryId, payroll: &Payroll) -> f64 {
    (state.countries.treasury[country] - payroll.public_due[country]).max(0.0)
}

/// Staffing moves gradually from last week's to what stores of inputs and room for output
/// allow, or to less if its company holds goods back. Nobody is hired to stand in an empty hall or to work for a state that is not there.
fn wanted_staffing(state: &State, defs: &Defs, holdings: &Holdings, building: BuildingId) -> f64 {
    if funding(state, defs, building) == (true, None)
        || equipment::explain_condition(state, defs, building, None) <= 0.0
    {
        return 0.0;
    }
    let most = 1.0 - holdings.held_back(state, defs, building);
    let target = production::usable_staffing(state, defs, building).min(most);
    match &state.buildings.last_run[building] {
        Some(run) => run.staffing + defs.economy.industry.hiring_speed * (target - run.staffing),
        None => target,
    }
}

/// Enslaved people are put to work first, and the jobs they cannot fill are open to the free.
fn count_jobs(state: &mut State, defs: &Defs, roster: &Roster, wanted: &IdVec<BuildingId, f64>) {
    state.pops.jobs.fill(0.0);
    state.pops.employed.fill(0.0);
    state.pops.unpaid.fill(Unpaid::default());
    for building in state.buildings.node.ids() {
        let node = state.buildings.node[building];
        for (profession, workers) in staff_of(state, defs, building) {
            let [free, enslaved] = roster.of_trade((node, profession));
            if let Some(pop) = free.or(enslaved) {
                state.pops.jobs[pop] += workers * wanted[building];
            }
        }
    }
    for (trade, enslaved) in &roster.enslaved_of {
        if let Some(free) = roster.pop_of.get(trade) {
            let taken = state.pops.jobs[*free].min(workers(state, defs, *enslaved));
            state.pops.jobs[*free] -= taken;
            state.pops.jobs[*enslaved] = taken;
        }
    }
}

/// Workers that a fully staffed building employs in each profession.
fn staff_of(
    state: &State,
    defs: &Defs,
    building: BuildingId,
) -> impl Iterator<Item = (ProfessionId, f64)> {
    let levels = f64::from(state.buildings.level[building]);
    let staff = defs.methods[state.buildings.method[building]]
        .workforce
        .clone();
    let staff = staff.into_iter();
    staff.map(move |staff| (staff.profession, f64::from(staff.workers) * levels))
}

/// Pounds a week that the jobs at each node would pay if all were filled for which there is anyone.
pub(crate) fn wages_on_offer(state: &State, defs: &Defs) -> IdVec<NodeId, f64> {
    let mut jobs: BTreeMap<(NodeId, ProfessionId), f64> = BTreeMap::new();
    for building in state.buildings.node.ids() {
        for (profession, workers) in staff_of(state, defs, building) {
            let trade = (state.buildings.node[building], profession);
            *jobs.entry(trade).or_default() += workers;
        }
    }
    let roster = Roster::new(state);
    let mut pounds: IdVec<NodeId, f64> = state.nodes.owner.iter().map(|_| 0.0).collect();
    for (trade, jobs) in jobs {
        let pops: Vec<PopId> = roster.of_trade(trade).into_iter().flatten().collect();
        let hands: f64 = pops.iter().map(|pop| workers(state, defs, *pop)).sum();
        if let Some(pop) = pops.first() {
            pounds[trade.0] += jobs.min(hands) * state.pops.wage[*pop];
        }
    }
    pounds
}

/// Who fills the jobs of a trade at a node.
struct Hands {
    /// Share of the jobs for which there is anyone. Every building gets the same share of those it
    /// wants.
    available: f64,
    /// With the share of these jobs that each of them takes.
    pops: Vec<(PopId, f64)>,
}

fn hands(state: &State, defs: &Defs, roster: &Roster, trade: (NodeId, ProfessionId)) -> Hands {
    let pops: Vec<PopId> = roster.of_trade(trade).into_iter().flatten().collect();
    let Labor { jobs, workers } = labor_of(state, defs, &pops);
    let available = match pops[..] {
        [] => 0.0,
        _ if jobs > workers => workers / jobs,
        _ => 1.0,
    };
    let taken: Vec<f64> = pops
        .iter()
        .map(|pop| state.pops.jobs[*pop].min(at_liberty(state, defs, *pop)))
        .collect();
    let all: f64 = taken.iter().sum();
    let alone = pops.len() == 1 || all <= 0.0;
    let shares = taken
        .iter()
        .map(|taken| if alone { 1.0 } else { taken / all });
    Hands {
        available,
        pops: pops.iter().copied().zip(shares).collect(),
    }
}

/// Jobs in a trade and workers for them, free and enslaved.
struct Labor {
    jobs: f64,
    workers: f64,
}

fn labor_of(state: &State, defs: &Defs, pops: &[PopId]) -> Labor {
    Labor {
        jobs: pops.iter().map(|pop| state.pops.jobs[*pop]).sum(),
        workers: pops.iter().map(|pop| at_liberty(state, defs, *pop)).sum(),
    }
}

pub(super) fn workers(state: &State, defs: &Defs, pop: PopId) -> f64 {
    state.pops.size[pop] * defs.economy.labor.workforce_share
}

/// How many times over the reference wage buys all needs of a fully employed pop at the prices that
/// people usually pay. Those moved from 80% to 90% of base prices, and wages with them (ADR-088):
/// otherwise workers buy less, and what they lack piles up with owners who do not spend it.
const NEEDS_BOUGHT: f64 = 1.25;

/// The usual wage of a profession at the price level of 1836.
pub(crate) fn reference_wage(defs: &Defs, profession: ProfessionId) -> f64 {
    needs_at_base(defs, profession) * (defs.budget.bank.normal_prices * NEEDS_BOUGHT)
}

/// What a worker of a fully employed pop has to earn to buy all its needs once at base prices.
pub(super) fn needs_at_base(defs: &Defs, profession: ProfessionId) -> f64 {
    let def = &defs.professions[profession];
    let base = defs.goods.iter().map(|good| good.base_price).collect();
    let per_person =
        (basket_cost(&def.basic_needs, &base) + basket_cost(&def.luxury_needs, &base)) / 1000.0;
    per_person / defs.economy.labor.workforce_share
}

/// Free and enslaved people compete for the same jobs, so their work has the same price.
pub(super) fn adjust_wages(state: &mut State, defs: &Defs) {
    let roster = Roster::new(state);
    for pop in state.pops.node.ids() {
        let trade = (state.pops.node[pop], state.pops.profession[pop]);
        let pops: Vec<PopId> = roster.of_trade(trade).into_iter().flatten().collect();
        let Labor { jobs, workers } = labor_of(state, defs, &pops);
        state.pops.labor_scarcity[pop] = super::market::scarcity(jobs, workers);
        state.pops.previous_wage[pop] = state.pops.wage[pop];
        state.pops.wage[pop] = explain_wage(defs, state, pop, None);
    }
}

/// `target = reference * (1 + swing * scarcity); wage += speed * (target - wage)`, written as
/// distances from the reference wage, which follows the price level (ADR-063).
pub(crate) fn explain_wage(
    defs: &Defs,
    state: &State,
    pop: PopId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let rules = &defs.economy.labor;
    let pops = &state.pops;
    let level = state.nodes.level[pops.node[pop]];
    let mut sum = Sum::new(out);
    sum.add(
        Cause::ReferenceWage,
        reference_wage(defs, pops.profession[pop]),
    );
    if level != 1.0 {
        sum.scale(Cause::PriceLevel, level);
    }
    let reference = sum.total();
    sum.add(
        Cause::CarriedOver,
        (1.0 - rules.wage_speed) * (pops.previous_wage[pop] - reference),
    );
    sum.add(
        Cause::Scarcity,
        rules.wage_speed * rules.wage_swing * pops.labor_scarcity[pop] * reference,
    );
    sum.total()
}
