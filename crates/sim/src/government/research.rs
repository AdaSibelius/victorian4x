//! Research points: who earns them, which branch gets them, and what they add up to.

use defs::{Cause, CountryId, Defs, IdVec, PopId, TechBranch, TechId, Term};

use crate::economy;
use crate::explain::Sum;
use crate::state::State;

/// Hand out a week's points. A tech that has cost enough is known from now on, and what is left
/// over waits for the next one of its branch.
pub(super) fn accrue(state: &mut State, defs: &Defs) {
    let rules = &defs.governance.research;
    let mut by_country: IdVec<CountryId, f64> =
        state.countries.research.iter().map(|_| 0.0).collect();
    let buildings = &state.buildings;
    for building in buildings.node.ids() {
        let Some(country) = state.nodes.owner[buildings.node[building]] else {
            continue;
        };
        let Some(run) = &buildings.last_run[building] else {
            continue;
        };
        for school in rules.schools.iter().filter(|s| s.method == run.method) {
            by_country[country] += school.points_per_level * economy::activity(defs, run);
        }
    }
    let pops = &state.pops;
    for pop in pops.node.ids() {
        if pops.enslaved[pop] {
            continue;
        }
        let Some(country) = state.nodes.owner[pops.node[pop]] else {
            continue;
        };
        if let Some(rate) = rules
            .scholars
            .iter()
            .find(|s| s.profession == pops.profession[pop])
        {
            by_country[country] += pops.size[pop] / 1000.0 * rate.amount;
        }
    }
    for country in state.countries.research.ids() {
        let total = by_country[country];
        for branch in TechBranch::ALL {
            let research = &mut state.countries.research[country];
            let share = research.shares.of(branch);
            // Match `Sum::scale` arithmetic identically.
            let points = total + (total * share - total);
            let at = branch as usize;
            research.spare[at] += points;
            let Some(tech) = research.active[at] else {
                continue;
            };
            let spent = research.progress.entry(tech).or_default();
            let left = defs.techs[tech].cost - *spent;
            if research.spare[at] < left {
                *spent += research.spare[at];
                research.spare[at] = 0.0;
            } else {
                research.spare[at] -= left;
                research.active[at] = None;
                research.progress.remove(&tech);
                state.countries.techs[country].insert(tech);
            }
        }
    }
}

/// Points a week, by the schools and scholars that earn them. Schools count by the work they
/// did last week: a large, fully staffed and supplied one does more per level.
pub(crate) fn explain_points(
    state: &State,
    defs: &Defs,
    country: CountryId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let rules = &defs.governance.research;
    let owns = |node| state.nodes.owner[node] == Some(country);
    let mut sum = Sum::new(out);
    let buildings = &state.buildings;
    for building in buildings.node.ids().filter(|b| owns(buildings.node[*b])) {
        let Some(run) = &buildings.last_run[building] else {
            continue;
        };
        for school in rules.schools.iter().filter(|s| s.method == run.method) {
            let points = school.points_per_level * economy::activity(defs, run);
            sum.add(Cause::Building(building), points);
        }
    }
    let pops = &state.pops;
    let free = |pop: &PopId| !pops.enslaved[*pop] && owns(pops.node[*pop]);
    for pop in pops.node.ids().filter(free) {
        let mut scholars = rules.scholars.iter();
        if let Some(rate) = scholars.find(|s| s.profession == pops.profession[pop]) {
            sum.add(Cause::Pop(pop), pops.size[pop] / 1000.0 * rate.amount);
        }
    }
    sum.total()
}

/// The part of the points that goes to one branch.
pub(crate) fn explain_branch_points(
    state: &State,
    defs: &Defs,
    country: CountryId,
    branch: TechBranch,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let mut points = Vec::new();
    explain_points(state, defs, country, Some(&mut points));
    let mut sum = Sum::new(out);
    for term in points {
        sum.add(term.cause, term.amount);
    }
    let share = state.countries.research[country].shares.of(branch);
    sum.scale(Cause::ResearchShare, share);
    sum.total()
}

/// Share of a tech's cost that is paid, from 0 to 1.
pub(crate) fn explain_progress(
    state: &State,
    defs: &Defs,
    country: CountryId,
    tech: TechId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let mut sum = Sum::new(out);
    sum.add(Cause::Whole, 1.0);
    if !state.countries.techs[country].contains(&tech) {
        let progress = &state.countries.research[country].progress;
        let spent = progress.get(&tech).copied().unwrap_or_default();
        sum.add(Cause::ResearchLeft, spent / defs.techs[tech].cost - 1.0);
    }
    sum.total()
}
