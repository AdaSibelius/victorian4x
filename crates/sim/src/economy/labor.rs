//! Jobs, hiring, and wages.

use defs::{BuildingId, Cause, CountryId, Defs, IdVec, PopId, ProfessionId, Term};

use super::roster::Roster;
use super::{basket_cost, equipment, is_public, production};
use crate::explain::Sum;
use crate::state::{Pops, State};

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
    pub(super) pounds: f64,
}

/// Buildings hire toward the staff they can use, limited by local workers and by the money
/// at hand, so wages can always be paid.
pub(super) fn hire(state: &mut State, defs: &Defs, roster: &Roster) -> Payroll {
    let wanted: IdVec<BuildingId, f64> = state
        .buildings
        .node
        .ids()
        .map(|building| wanted_staffing(state, defs, building))
        .collect();
    count_jobs(state, defs, roster, &wanted);

    let mut payroll = Payroll {
        staffing: IdVec::default(),
        wages: Vec::new(),
        due: IdVec::default(),
        public_due: state.countries.treasury.iter().map(|_| 0.0).collect(),
    };
    for building in state.buildings.node.ids() {
        let staff = staff_of(state, defs, roster, building);
        let available = staff
            .iter()
            .map(|(pop, _)| pop.map_or(0.0, |pop| share_available(state, defs, pop)))
            .fold(1.0, f64::min);
        let full_cost: f64 = staff
            .iter()
            .filter_map(|(pop, workers)| pop.map(|pop| workers * state.pops.wage[pop]))
            .sum();
        let (public, owner) = funding(state, defs, building);
        let funds = match (public, owner) {
            (true, Some(country)) => state_funds(state, defs, country, &payroll),
            (true, None) => 0.0,
            (false, _) => state.buildings.cash[building],
        };
        let mut staffing = wanted[building] * available;
        if full_cost * staffing > funds {
            staffing = funds / full_cost;
        }
        for (pop, workers) in staff {
            let Some(pop) = pop else { continue };
            state.pops.employed[pop] += workers * staffing;
            payroll.wages.push(Wages {
                building,
                pop,
                pounds: workers * staffing * state.pops.wage[pop],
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
        state.nodes.owner[state.buildings.node[building]],
    )
}

/// Pounds a state can still spend this week, with its credit and after wages owed.
pub(super) fn state_funds(
    state: &State,
    defs: &Defs,
    country: CountryId,
    payroll: &Payroll,
) -> f64 {
    let credit = defs.economy.state.credit_limit;
    (state.countries.treasury[country] + credit - payroll.public_due[country]).max(0.0)
}

/// Staffing moves gradually from last week's to what stores of inputs and room for output
/// allow. Nobody is hired to stand in an empty hall or to work for a state that is not there.
fn wanted_staffing(state: &State, defs: &Defs, building: BuildingId) -> f64 {
    if funding(state, defs, building) == (true, None)
        || equipment::explain_condition(state, defs, building, None) <= 0.0
    {
        return 0.0;
    }
    let target = production::usable_staffing(state, defs, building);
    match &state.buildings.last_run[building] {
        Some(run) => run.staffing + defs.economy.industry.hiring_speed * (target - run.staffing),
        None => target,
    }
}

fn count_jobs(state: &mut State, defs: &Defs, roster: &Roster, wanted: &IdVec<BuildingId, f64>) {
    state.pops.jobs.fill(0.0);
    state.pops.employed.fill(0.0);
    for building in state.buildings.node.ids() {
        for (pop, workers) in staff_of(state, defs, roster, building) {
            if let Some(pop) = pop {
                state.pops.jobs[pop] += workers * wanted[building];
            }
        }
    }
}

/// Workers a fully staffed building employs from each local pop. `None` is a profession
/// nobody here has.
fn staff_of(
    state: &State,
    defs: &Defs,
    roster: &Roster,
    building: BuildingId,
) -> Vec<(Option<PopId>, f64)> {
    let node = state.buildings.node[building];
    let levels = f64::from(state.buildings.level[building]);
    defs.methods[state.buildings.method[building]]
        .workforce
        .iter()
        .map(|staff| {
            let pop = roster.pop_of.get(&(node, staff.profession)).copied();
            (pop, f64::from(staff.workers) * levels)
        })
        .collect()
}

pub(super) fn workers(state: &State, defs: &Defs, pop: PopId) -> f64 {
    state.pops.size[pop] * defs.economy.labor.workforce_share
}

/// When a pop is short of workers, every building gets the same share of those it wants.
fn share_available(state: &State, defs: &Defs, pop: PopId) -> f64 {
    let (jobs, workers) = (state.pops.jobs[pop], workers(state, defs, pop));
    if jobs > workers {
        workers / jobs
    } else {
        1.0
    }
}

/// The wage at which a fully employed pop can buy all its needs once at base prices.
pub(crate) fn reference_wage(defs: &Defs, profession: ProfessionId) -> f64 {
    let def = &defs.professions[profession];
    let base = defs.goods.iter().map(|good| good.base_price).collect();
    let per_person =
        (basket_cost(&def.basic_needs, &base) + basket_cost(&def.luxury_needs, &base)) / 1000.0;
    per_person / defs.economy.labor.workforce_share
}

pub(super) fn adjust_wages(state: &mut State, defs: &Defs) {
    for pop in state.pops.node.ids() {
        let (jobs, workers) = (state.pops.jobs[pop], workers(state, defs, pop));
        state.pops.labor_scarcity[pop] = super::market::scarcity(jobs, workers);
        state.pops.previous_wage[pop] = state.pops.wage[pop];
        state.pops.wage[pop] = explain_wage(defs, &state.pops, pop, None);
    }
}

/// `target = reference * (1 + swing * scarcity); wage += speed * (target - wage)`, written as
/// distances from the reference wage.
pub(crate) fn explain_wage(
    defs: &Defs,
    pops: &Pops,
    pop: PopId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let rules = &defs.economy.labor;
    let reference = reference_wage(defs, pops.profession[pop]);
    let mut sum = Sum::new(out);
    sum.add(Cause::ReferenceWage, reference);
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
