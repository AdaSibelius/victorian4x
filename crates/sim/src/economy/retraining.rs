//! People who learn a trade that their node is short of.

use defs::{Defs, NodeId, PopId};

use super::labor::workers;
use super::land::at_liberty;
use super::livings::is_owner;
use super::roster::Roster;
use crate::state::State;

/// Once a month, some of those on a plot, unless they are bound to it, or without a living take up the trades with more jobs than
/// workers, the faster the more teachers there are. They bring their share of their savings along.
pub(super) fn retrain(state: &mut State, defs: &Defs) {
    let roster = Roster::new(state);
    for node in state.nodes.owner.ids() {
        retrain_at(state, defs, &roster, node);
    }
}

fn retrain_at(state: &mut State, defs: &Defs, roster: &Roster, node: NodeId) {
    let rules = &defs.livelihoods.retraining;
    let per_worker = 1.0 / defs.economy.labor.workforce_share;
    let pops = roster.pops[node].iter().copied();
    let learns = |pop: &PopId| !is_owner(state, defs, *pop) && !state.pops.enslaved[*pop];
    let pops: Vec<PopId> = pops.filter(learns).collect();
    let short = |pop: PopId| {
        let wanted = state.pops.jobs[pop] * (1.0 + rules.spare);
        (wanted - workers(state, defs, pop)).max(0.0) * per_worker
    };
    let free = |pop: PopId| {
        let hired = state.pops.employed[pop];
        let livings = &state.pops.livings[pop];
        let settled = hired + livings.total() - livings.land;
        (at_liberty(state, defs, pop) - settled).max(0.0) * per_worker
    };
    let here = || roster.pops[node].iter();
    let teachers: f64 = here().map(|pop| state.pops.livings[*pop].school).sum();
    let people: f64 = here().map(|pop| state.pops.size[*pop]).sum();
    // Nobody learns anything where nobody lives.
    let taught = defs.budget.schools.learning * teachers * 1000.0 / people.max(1.0);
    let wanted: Vec<f64> = pops.iter().map(|pop| short(*pop)).collect();
    let willing = pops.iter().zip(&wanted).map(|(pop, short)| {
        // A trade that lacks people does not send any away.
        let stays = *short > 0.0;
        if stays {
            0.0
        } else {
            free(*pop) * rules.share_per_month * (1.0 + taught)
        }
    });
    let willing: Vec<f64> = willing.collect();
    let (jobs, people): (f64, f64) = (wanted.iter().sum(), willing.iter().sum());
    let moving = jobs.min(people);
    if moving <= 0.0 {
        return;
    }
    let mut pounds = 0.0;
    for (pop, willing) in pops.iter().zip(willing) {
        let leaving = willing * moving / people;
        if leaving <= 0.0 {
            continue;
        }
        let taken = state.pops.wealth[*pop] * leaving / state.pops.size[*pop];
        pounds += taken;
        change(state, *pop, -leaving, -taken);
    }
    for (pop, wanted) in pops.iter().zip(wanted) {
        let share = wanted / jobs;
        change(state, *pop, moving * share, pounds * share);
    }
}

fn change(state: &mut State, pop: PopId, people: f64, pounds: f64) {
    state.pops.size[pop] += people;
    state.pops.census[pop].retrained += people;
    state.pops.wealth[pop] += pounds;
    state.pops.savings[pop].moved += pounds;
}
