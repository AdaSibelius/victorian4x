//! How fleets and armies make up for their losses, with goods from the market and men from the
//! place where they are.

use defs::{Defs, DesignStat, FormationId, GoodId, NodeId, PopId};

use super::design::explain_design;
use crate::state::State;

const DAYS_PER_WEEK: f64 = 7.0;

/// Losses are made good only at rest and at home, where the country can call people up.
fn can_recover(state: &State, formation: FormationId) -> bool {
    let formations = &state.forces.formations;
    let country = formations.country[formation];
    formations.voyage[formation].is_none()
        && formations.mission[formation].is_none()
        && state.governor(formations.node[formation]) == Some(country)
}

/// Units of a good that go into the whole formation.
fn cost(state: &State, defs: &Defs, formation: FormationId, stat: DesignStat) -> f64 {
    let formations = &state.forces.formations;
    let parts = &state.forces.designs.parts[formations.design[formation]];
    explain_design(defs, parts, stat, None) * f64::from(formations.count[formation])
}

/// Goods for what it can regain in a week, less what is there.
pub(crate) fn missing(state: &State, defs: &Defs, formation: FormationId) -> Vec<(GoodId, f64)> {
    let formations = &state.forces.formations;
    let lost = 1.0 - formations.strength[formation];
    if lost <= 0.0 || !can_recover(state, formation) {
        return Vec::new();
    }
    let share = lost.min(defs.diplomacy.recovery.refit_per_week);
    let goods = defs.goods.ids().map(|good| {
        let wanted = share * cost(state, defs, formation, DesignStat::Cost(good));
        (good, wanted - formations.refit[formation][good])
    });
    goods.filter(|(_, amount)| *amount > 0.0).collect()
}

/// A day of repairs and recruitment, as far as goods and people last.
pub(super) fn refit(state: &mut State, defs: &Defs) {
    let rules = &defs.diplomacy.recovery;
    for formation in state.forces.formations.strength.ids() {
        let formations = &state.forces.formations;
        let lost = 1.0 - formations.strength[formation];
        if lost <= 0.0 || !can_recover(state, formation) {
            continue;
        }
        let node = formations.node[formation];
        let mut gained = lost.min(rules.refit_per_week / DAYS_PER_WEEK);
        for good in defs.goods.ids() {
            let whole = cost(state, defs, formation, DesignStat::Cost(good));
            if whole > 0.0 {
                gained = gained.min(formations.refit[formation][good] / whole);
            }
        }
        let soldiers = cost(state, defs, formation, DesignStat::Soldiers);
        let willing = rules.recruits_per_week / DAYS_PER_WEEK * people(state, node);
        if soldiers > 0.0 {
            gained = gained.min(willing / soldiers);
        }
        call_up(state, node, gained * soldiers);
        for good in defs.goods.ids() {
            let used = gained * cost(state, defs, formation, DesignStat::Cost(good));
            let stored = &mut state.forces.formations.refit[formation][good];
            *stored = (*stored - used).max(0.0);
        }
        let strength = &mut state.forces.formations.strength[formation];
        *strength = (*strength + gained).min(1.0);
    }
}

/// Those who can be called up.
fn free_pops_at(state: &State, node: NodeId) -> impl Iterator<Item = PopId> + '_ {
    let pops = state.pops_at(node);
    pops.filter(|pop| !state.pops.enslaved[*pop])
}

fn people(state: &State, node: NodeId) -> f64 {
    free_pops_at(state, node)
        .map(|pop| state.pops.size[pop])
        .sum()
}

/// Every free pop at the node gives the same share of its people, who leave their savings behind.
fn call_up(state: &mut State, node: NodeId, soldiers: f64) {
    if soldiers <= 0.0 {
        return;
    }
    let share = soldiers / people(state, node);
    let pops: Vec<PopId> = free_pops_at(state, node).collect();
    for pop in pops {
        let leaving = state.pops.size[pop] * share;
        state.pops.size[pop] -= leaving;
        state.pops.census[pop].moved -= leaving;
    }
}
