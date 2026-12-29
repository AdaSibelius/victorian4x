//! Births, deaths, and moves to a better life.

use std::collections::{BTreeMap, BTreeSet};

use defs::{Defs, IdVec, NodeId, PopId, ProfessionId};

use super::labor::workers;
use super::land::serfs;
use super::roster::Roster;
use super::welfare::{basic_needs_met, explain_standard_of_living, MOST_POINTS};
use crate::state::{Census, State};

pub(super) struct Move {
    pub(super) from: PopId,
    pub(super) to: NodeId,
    /// Share of the pop's people and wealth.
    pub(super) share: f64,
}

/// Part of every pop moves along a link to the best place for its profession in the same
/// country. All pops decide on the same day, before anyone moves. Neither serfs nor enslaved people
/// can.
pub(super) fn migrate(state: &mut State, defs: &Defs) {
    let roster = Roster::new(state);
    let life: IdVec<PopId, f64> = state
        .pops
        .node
        .ids()
        .map(|pop| explain_standard_of_living(defs, &state.pops, pop, None))
        .collect();
    let average = averages(state, &roster, &life);
    let neighbors = neighbors(state, defs);
    let mut moves = Vec::new();
    let free = |pop: &PopId| !state.pops.enslaved[*pop];
    for from in state.pops.node.ids().filter(free) {
        let profession = state.pops.profession[from];
        let mut best = (life[from], None);
        for to in &neighbors[state.pops.node[from]] {
            let there = match roster.pop_of.get(&(*to, profession)) {
                Some(pop) => life[*pop],
                None if has_jobs(state, defs, &roster, *to, profession) => average[*to],
                None => continue,
            };
            if there > best.0 {
                best = (there, Some(*to));
            }
        }
        if let (there, Some(to)) = best {
            let pull = (there - life[from]) / MOST_POINTS;
            let rate = defs.economy.population.migration_per_month * pull;
            let share = rate * share_at_liberty(state, defs, from);
            moves.push(Move { from, to, share });
        }
    }
    settle(state, defs, roster.pop_of, &moves, |census| {
        &mut census.moved
    });
}

fn share_at_liberty(state: &State, defs: &Defs, pop: PopId) -> f64 {
    let serfs = serfs(state, defs, pop);
    if serfs > 0.0 {
        1.0 - serfs / workers(state, defs, pop)
    } else {
        1.0
    }
}

/// Everyone who moves takes their share of the savings along. `entry` is where the census writes
/// them down.
pub(super) fn settle(
    state: &mut State,
    defs: &Defs,
    mut pop_of: BTreeMap<(NodeId, ProfessionId), PopId>,
    moves: &[Move],
    entry: impl Fn(&mut Census) -> &mut f64,
) {
    // Measured before anyone moves, so newcomers do not move on in the same month.
    let parties: Vec<_> = moves
        .iter()
        .map(|m| {
            let pops = &state.pops;
            (pops.size[m.from] * m.share, pops.wealth[m.from] * m.share)
        })
        .collect();
    for (Move { from, to, .. }, (people, pounds)) in moves.iter().zip(parties) {
        let profession = state.pops.profession[*from];
        let to = pop_of.entry((*to, profession));
        let to = *to.or_insert_with_key(|(node, _)| found(state, defs, *node, *from));
        state.pops.size[*from] -= people;
        state.pops.wealth[*from] -= pounds;
        state.pops.size[to] += people;
        state.pops.wealth[to] += pounds;
        for (pop, sign) in [(*from, -1.0), (to, 1.0)] {
            *entry(&mut state.pops.census[pop]) += sign * people;
            state.pops.savings[pop].moved += sign * pounds;
        }
    }
}

/// A free pop at a node without anyone in it yet, for people who leave `from`. It has what that has,
/// except for wealth, and the usual wage of the place.
pub(super) fn found(state: &mut State, defs: &Defs, node: NodeId, from: PopId) -> PopId {
    let profession = state.pops.profession[from];
    let founded = state.pops.add_empty(defs, node, profession);
    state.pops.basic[founded] = state.pops.basic[from].clone();
    state.pops.wage[founded] *= state.nodes.level[node];
    state.pops.previous_wage[founded] = state.pops.wage[founded];
    founded
}

/// The standard of living of the average person at each node.
fn averages(state: &State, roster: &Roster, life: &IdVec<PopId, f64>) -> IdVec<NodeId, f64> {
    let average = |pops: &Vec<PopId>| {
        let people: f64 = pops.iter().map(|pop| state.pops.size[*pop]).sum();
        let points: f64 = pops
            .iter()
            .map(|pop| state.pops.size[*pop] * life[*pop])
            .sum();
        if people > 0.0 {
            points / people
        } else {
            0.0
        }
    };
    roster.pops.iter().map(average).collect()
}

/// Nodes of the same country one link away. Several links to one node count once.
fn neighbors(state: &State, defs: &Defs) -> IdVec<NodeId, BTreeSet<NodeId>> {
    let mut neighbors: IdVec<NodeId, BTreeSet<NodeId>> =
        state.nodes.owner.iter().map(|_| BTreeSet::new()).collect();
    for link in defs.scenario.links.iter() {
        let (from, to) = (state.governor(link.from), state.governor(link.to));
        if from.is_some() && from == to {
            neighbors[link.from].insert(link.to);
            neighbors[link.to].insert(link.from);
        }
    }
    neighbors
}

fn has_jobs(
    state: &State,
    defs: &Defs,
    roster: &Roster,
    node: NodeId,
    profession: ProfessionId,
) -> bool {
    roster.buildings[node].iter().any(|building| {
        defs.methods[state.buildings.method[*building]]
            .workforce
            .iter()
            .any(|staff| staff.profession == profession)
    })
}

pub(super) fn grow(state: &mut State, defs: &Defs) {
    let rules = &defs.economy.population;
    for pop in state.pops.size.ids() {
        let hunger = 1.0 - basic_needs_met(defs, &state.pops, pop);
        let per_year =
            rules.births_per_year - rules.deaths_per_year - rules.hunger_deaths_per_year * hunger;
        let size = &mut state.pops.size[pop];
        let monthly = *size / 12.0;
        *size *= 1.0 + per_year / 12.0;
        let census = &mut state.pops.census[pop];
        census.births += rules.births_per_year * monthly;
        census.deaths -= rules.deaths_per_year * monthly;
        census.hunger_deaths -= rules.hunger_deaths_per_year * hunger * monthly;
    }
}
