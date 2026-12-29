//! People without a living who leave their country for a plot abroad (ADR-058).

use defs::{Defs, IdVec, NodeId};

use super::livings::idle;
use super::population::{settle, Move};
use super::roster::Roster;
use crate::state::State;

/// Fewer workers without a living than this do not keep a place from taking in others.
const HARDLY_ANYONE: f64 = 1.0;

/// Once a month, a few of those without a living cross an open link to the foreign or frontier place
/// with the most plots to spare.
pub(super) fn emigrate(state: &mut State, defs: &Defs) {
    let share = defs.livelihoods.emigration.share_per_month;
    if share <= 0.0 {
        return;
    }
    let roster = Roster::new(state);
    let mut room = room(state, defs, &roster);
    let abroad = abroad(state, defs);
    let mut moves = Vec::new();
    for from in state.pops.node.ids() {
        let leaving = share * idle(state, defs, from) / defs.economy.labor.workforce_share;
        let places = abroad[state.pops.node[from]].iter().copied();
        let best = places.max_by(|a, b| room[*a].total_cmp(&room[*b]).then(b.cmp(a)));
        let Some(to) = best.filter(|to| leaving > 0.0 && room[*to] > 0.0) else {
            continue;
        };
        let people = leaving.min(room[to]);
        room[to] -= people;
        let share = people / state.pops.size[from];
        moves.push(Move { from, to, share });
    }
    settle(state, defs, roster.pop_of, &moves, |census| {
        &mut census.emigrated
    });
}

/// People for whom there are plots at every node, none where others are waiting for one.
fn room(state: &State, defs: &Defs, roster: &Roster) -> IdVec<NodeId, f64> {
    let room = roster.pops.ids().map(|node| {
        let pops = || roster.pops[node].iter().copied();
        let waiting: f64 = pops().map(|pop| idle(state, defs, pop)).sum();
        if waiting > HARDLY_ANYONE {
            return 0.0;
        }
        let taken: f64 = pops().map(|pop| state.pops.livings[pop].land).sum();
        let left = f64::from(defs.scenario.nodes[node].plots) - taken;
        left.max(0.0) / defs.economy.labor.workforce_share
    });
    room.collect()
}

/// The places one usable link away that belong to someone else or to nobody.
fn abroad(state: &State, defs: &Defs) -> IdVec<NodeId, Vec<NodeId>> {
    let mut abroad: IdVec<NodeId, Vec<NodeId>> =
        state.nodes.owner.iter().map(|_| Vec::new()).collect();
    for (link, _) in super::joined(defs, state) {
        let def = &defs.scenario.links[link];
        let owner = |node| state.nodes.owner[node];
        if state.links.open[link] <= 0.0 || owner(def.from) == owner(def.to) {
            continue;
        }
        for (from, to) in [(def.from, def.to), (def.to, def.from)] {
            if owner(from).is_some() {
                abroad[from].push(to);
            }
        }
    }
    abroad
}
