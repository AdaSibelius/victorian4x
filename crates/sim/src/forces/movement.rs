//! Fleets sail between ports as far as their coal lasts. Armies march over their own country's
//! roads, canals, and railways, and cross the sea between its ports.

use defs::{Arm, Defs, DesignStat, FormationId, IdVec, LinkId, NodeId, Term};

use super::design::{self, explain_design};
use crate::economy;
use crate::state::{State, Voyage};
use crate::CommandRejection;

/// Days until a formation that leaves now reaches a node.
pub(crate) fn plan_move(
    state: &State,
    defs: &Defs,
    formation: FormationId,
    to: NodeId,
) -> Result<u64, CommandRejection> {
    let formations = &state.forces.formations;
    if formations.voyage[formation].is_some() {
        return Err(CommandRejection::UnderWay);
    }
    let from = formations.node[formation];
    if from == to {
        return Err(CommandRejection::AlreadyThere);
    }
    let parts = &state.forces.designs.parts[formations.design[formation]];
    let ships = design::check(defs, parts) == Ok(Arm::Ships);
    let country = Some(formations.country[formation]);
    let length = |link: LinkId, sea: bool| {
        let def = &defs.scenario.links[link];
        if ships {
            return sea.then_some(def.distance_km);
        }
        let ours = [def.from, def.to].map(|node| state.nodes.owner[node] == country);
        (ours == [true, true]).then(|| f64::from(economy::transit_days(defs, link)))
    };
    let way = shortest(state, defs, from, to, length).ok_or(CommandRejection::NoWay)?;
    if !ships {
        return Ok(way.ceil() as u64);
    }
    if way > explain_range(state, defs, formation, None) {
        return Err(CommandRejection::OutOfRange);
    }
    Ok((way / design::km_per_day(defs, parts)).ceil() as u64)
}

/// The least sum of link lengths between two nodes. Links without a length cannot be used.
fn shortest(
    state: &State,
    defs: &Defs,
    from: NodeId,
    to: NodeId,
    length: impl Fn(LinkId, bool) -> Option<f64>,
) -> Option<f64> {
    let links = economy::joined(defs, state).into_iter();
    let links: Vec<_> = links
        .filter_map(|(link, sea)| {
            let def = &defs.scenario.links[link];
            length(link, sea).map(|length| (def.from, def.to, length))
        })
        .collect();
    let mut best: IdVec<NodeId, f64> = state.nodes.owner.iter().map(|_| f64::INFINITY).collect();
    best[from] = 0.0;
    let mut improved = true;
    while improved {
        improved = false;
        for &(a, b, length) in &links {
            for (near, far) in [(a, b), (b, a)] {
                if best[near] + length < best[far] {
                    best[far] = best[near] + length;
                    improved = true;
                }
            }
        }
    }
    Some(best[to]).filter(|length| length.is_finite())
}

/// An earlier command of the same day may have sent the formation elsewhere. Then it stays with
/// that one.
pub(crate) fn order_move(state: &mut State, defs: &Defs, formation: FormationId, to: NodeId) {
    if let Ok(days) = plan_move(state, defs, formation, to) {
        let arrives = state.days_elapsed + days;
        state.forces.formations.voyage[formation] = Some(Voyage { to, arrives });
    }
}

pub(super) fn arrive(state: &mut State) {
    let today = state.days_elapsed;
    let formations = &mut state.forces.formations;
    for formation in formations.node.ids() {
        let voyage = &mut formations.voyage[formation];
        if let Some(Voyage { to, .. }) = voyage.filter(|voyage| voyage.arrives <= today) {
            formations.node[formation] = to;
            *voyage = None;
        }
    }
}

/// Kilometers that a fleet can sail with the coal it has on board. 0 for armies.
pub(crate) fn explain_range(
    state: &State,
    defs: &Defs,
    formation: FormationId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let formations = &state.forces.formations;
    let parts = &state.forces.designs.parts[formations.design[formation]];
    if explain_design(defs, parts, DesignStat::Speed, None) <= 0.0 {
        return 0.0;
    }
    let tons = defs.military.ships.fuel.map_or(0.0, |fuel| {
        formations.stores[formation][fuel] * defs.goods[fuel].tons_per_unit
    });
    let per_ship = tons / f64::from(formations.count[formation]);
    design::explain_range(defs, parts, per_ship, out)
}
