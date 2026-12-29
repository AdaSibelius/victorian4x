//! People held in slavery (ADR-059): what they are given instead of a wage, by whom, and how they
//! become free. Serfs are in `land`.

use std::collections::BTreeMap;

use defs::{Cause, Defs, NodeId, PopId, ProfessionId, Term};

use super::finance;
use super::labor::workers;
use super::roster::Roster;
use super::{basket_cost, land};
use crate::explain::Sum;
use crate::government::allows_slavery;
use crate::state::{State, Unpaid};

/// Pounds a week for the keep of one enslaved worker and those who live with them.
fn keep_of(state: &State, defs: &Defs, pop: PopId) -> f64 {
    let needs = &defs.professions[state.pops.profession[pop]].basic_needs;
    let price = &state.nodes.market[state.pops.node[pop]].price;
    let per_person = basket_cost(needs, price) / 1000.0;
    defs.livelihoods.slavery.keep * per_person / defs.economy.labor.workforce_share
}

/// Pounds a week that a worker costs whoever employs them. Nobody spends more on keep than on a wage.
pub(super) fn cost_of(state: &State, defs: &Defs, pop: PopId) -> f64 {
    let wage = state.pops.wage[pop];
    if state.pops.enslaved[pop] {
        keep_of(state, defs, pop).min(wage)
    } else {
        wage
    }
}

fn give(state: &mut State, pop: PopId, pounds: f64) {
    state.pops.wealth[pop] += pounds;
    state.pops.savings[pop].keep += pounds;
}

/// For a week's work, untaxed because it is no income.
pub(super) fn keep_at_work(state: &mut State, pop: PopId, workers: f64, pounds: f64) {
    give(state, pop, pounds);
    let due = workers * state.pops.wage[pop];
    let unpaid = &mut state.pops.unpaid[pop];
    unpaid.wages_due += due;
    unpaid.keep += pounds;
}

/// The owners of the place keep those whom no building used last week, as far as their savings last.
pub(super) fn keep_the_others(state: &mut State, defs: &Defs, roster: &Roster) {
    for pop in roster.enslaved_of.values().copied() {
        let idle = workers(state, defs, pop) - state.pops.employed[pop];
        let owners = finance::owners(state, defs, roster, state.pops.node[pop]);
        let savings: f64 = owners.iter().map(|owner| state.pops.wealth[*owner]).sum();
        let given = (idle * keep_of(state, defs, pop)).min(savings);
        if given <= 0.0 {
            continue;
        }
        for owner in owners {
            let part = state.pops.wealth[owner] * given / savings;
            state.pops.wealth[owner] -= part;
            state.pops.savings[owner].keep -= part;
        }
        give(state, pop, given);
    }
}

/// Wherever the law forbids slavery, by a reform or under a new government, people are free from
/// this week on. They join the free people of their trade there, with what they have.
pub(super) fn abolish(state: &mut State, defs: &Defs) {
    let held = |pop: &PopId| state.pops.enslaved[*pop] && state.pops.size[*pop] > 0.0;
    let held: Vec<PopId> = state.pops.node.ids().filter(held).collect();
    if held.is_empty() {
        return;
    }
    let mut free: BTreeMap<(NodeId, ProfessionId), PopId> = Roster::new(state).pop_of;
    for from in held {
        let (node, profession) = (state.pops.node[from], state.pops.profession[from]);
        let governor = state.governor(node);
        if governor.is_none_or(|country| allows_slavery(defs, state.countries.laws[country])) {
            continue;
        }
        let to = *free.entry((node, profession)).or_insert_with(|| {
            let founded = state.pops.add_empty(defs, node, profession);
            state.pops.basic[founded] = state.pops.basic[from].clone();
            founded
        });
        let pops = &mut state.pops;
        let (people, pounds) = (pops.size[from], pops.wealth[from]);
        for (pop, sign) in [(from, -1.0), (to, 1.0)] {
            pops.census[pop].freed += sign * people;
            pops.savings[pop].moved += sign * pounds;
        }
        pops.size[to] += people;
        pops.wealth[to] += pounds;
        (pops.size[from], pops.wealth[from]) = (0.0, 0.0);
        pops.unpaid[from] = Unpaid::default();
    }
}

/// Pounds that enslaved people would have earned with last week's work, less what they were given
/// for it.
pub(crate) fn explain_unpaid_work(state: &State, pop: PopId, out: Option<&mut Vec<Term>>) -> f64 {
    let unpaid = &state.pops.unpaid[pop];
    let mut sum = Sum::new(out);
    sum.add(Cause::WagesDue, unpaid.wages_due);
    sum.add(Cause::Keep, -unpaid.keep);
    sum.total()
}

/// People of a pop who are enslaved or serfs.
pub(crate) fn in_bondage(state: &State, defs: &Defs, pop: PopId) -> f64 {
    if state.pops.enslaved[pop] {
        state.pops.size[pop]
    } else {
        land::serfs(state, defs, pop) / defs.economy.labor.workforce_share
    }
}
