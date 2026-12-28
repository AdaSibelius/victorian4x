//! Fleets that fight for sea lanes and close them to the enemy.

use defs::{Cause, CountryId, Defs, FormationId, LinkId, Mission, Term, WarId};

use crate::explain::Sum;
use crate::forces;
use crate::state::State;

/// Fleets of one side of a war that patrol a sea lane.
pub(crate) fn patrols(state: &State, war: WarId, side: usize, lane: LinkId) -> Vec<FormationId> {
    let formations = &state.forces.formations;
    let members = &state.diplomacy.wars[war].sides[side].members;
    let there = |id: &FormationId| {
        formations.mission[*id] == Some(Mission::SeaLane(lane))
            && members.contains(&formations.country[*id])
    };
    formations.mission.ids().filter(there).collect()
}

/// Power that closes a whole sea lane, if no enemy is there.
pub(crate) fn power_to_close(defs: &Defs, lane: LinkId) -> f64 {
    let thousands = defs.scenario.links[lane].distance_km / 1000.0;
    defs.diplomacy.seas.power_per_1000_km * thousands
}

/// Share of a sea lane that one side of a war controls, from 0 to 1: what its fleets have more
/// than the enemy's there, against what a lane of that length takes.
pub(crate) fn explain_control(
    state: &State,
    defs: &Defs,
    war: WarId,
    side: usize,
    lane: LinkId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let mut sum = Sum::new(out);
    for (side, sign) in [(side, 1.0), (1 - side, -1.0)] {
        for fleet in patrols(state, war, side, lane) {
            let power = forces::explain_power(state, defs, fleet, None);
            sum.add(Cause::Formation(fleet), sign * power);
        }
    }
    if sum.total() < 0.0 {
        sum.add(Cause::Limit, -sum.total());
    }
    if sum.total() > 0.0 {
        sum.scale(Cause::LaneLength, 1.0 / power_to_close(defs, lane));
        if sum.total() > 1.0 {
            sum.add(Cause::Limit, 1.0 - sum.total());
        }
    }
    sum.total()
}

/// The war and the side whose fleets close a sea lane the most, and how much of it. They close
/// lanes to ports that the enemy holds, whoever sails there.
fn blockader(state: &State, defs: &Defs, lane: LinkId) -> Option<(WarId, usize, f64)> {
    let def = &defs.scenario.links[lane];
    let holders = [def.from, def.to].map(|node| state.holder(node));
    let mut most = None;
    for war in state.diplomacy.fought() {
        let enemies = &state.diplomacy.wars[war].sides;
        for side in [0, 1] {
            let enemy = |holder: &CountryId| enemies[1 - side].members.contains(holder);
            if !holders.iter().flatten().any(enemy) {
                continue;
            }
            let closed = explain_control(state, defs, war, side, lane, None);
            if closed > most.map_or(0.0, |(_, _, closed)| closed) {
                most = Some((war, side, closed));
            }
        }
    }
    most
}

/// Share of a sea lane's capacity that enemy fleets close.
pub(crate) fn explain_blockade(
    state: &State,
    defs: &Defs,
    lane: LinkId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    match blockader(state, defs, lane) {
        Some((war, side, _)) => explain_control(state, defs, war, side, lane, out),
        None => 0.0,
    }
}

pub(super) fn enforce_blockades(state: &mut State, defs: &Defs) {
    for lane in sea_lanes(defs) {
        state.links.open[lane] = 1.0 - explain_blockade(state, defs, lane, None);
    }
}

fn sea_lanes(defs: &Defs) -> impl Iterator<Item = LinkId> + '_ {
    let links = defs.scenario.links.ids();
    links.filter(|link| defs.link_modes[defs.scenario.links[*link].mode].sea)
}

/// Enemy fleets on the same sea lane fight each other.
pub(super) fn fight(state: &mut State, defs: &Defs, war: WarId) {
    let rate = defs.diplomacy.seas.losses_per_day;
    for lane in sea_lanes(defs) {
        let fleets = [0, 1].map(|side| patrols(state, war, side, lane));
        let power = [0, 1].map(|side: usize| {
            let fleets = fleets[side].iter();
            let power = fleets.map(|fleet| forces::explain_power(state, defs, *fleet, None));
            power.sum()
        });
        super::clash(state, defs, war, fleets, power, rate);
    }
}

/// Another day on which a part of each side's sea trade stood still.
pub(super) fn count_stopped_trade(state: &mut State, defs: &Defs, war: WarId) {
    for side in [0, 1] {
        let (mut lanes, mut closed) = (0.0, 0.0);
        for lane in sea_lanes(defs) {
            let def = &defs.scenario.links[lane];
            let ours = |node| {
                let holder = state.holder(node);
                holder.is_some_and(|h| state.diplomacy.wars[war].sides[side].members.contains(&h))
            };
            if ours(def.from) || ours(def.to) {
                lanes += 1.0;
                closed += explain_control(state, defs, war, 1 - side, lane, None);
            }
        }
        if lanes > 0.0 {
            state.diplomacy.wars[war].sides[side].trade_stopped += closed / lanes;
        }
    }
}
