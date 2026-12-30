//! Fleets sail between ports as far as their coal lasts. Armies march over roads, canals, and
//! railways between nodes that are open to them, and cross the sea between such ports.

use defs::{Arm, Defs, DesignStat, FormationId, IdVec, LinkId, NodeId, Term};

use super::arm_of;
use super::design::{self, explain_design};
use crate::diplomacy::{admits, open_to};
use crate::economy;
use crate::graph::Graph;
use crate::state::{State, Voyage};
use crate::CommandRejection;

/// Every way that a formation could take today. Whoever compares places looks it up once.
pub(crate) struct Ways<'a> {
    state: &'a State,
    defs: &'a Defs,
    formation: FormationId,
    /// Kilometers for ships, and days for armies.
    lengths: IdVec<NodeId, f64>,
}

impl<'a> Ways<'a> {
    pub(crate) fn new(
        state: &'a State,
        defs: &'a Defs,
        formation: FormationId,
    ) -> Result<Self, CommandRejection> {
        let formations = &state.forces.formations;
        if formations.voyage[formation].is_some() {
            return Err(CommandRejection::UnderWay);
        }
        let from = formations.node[formation];
        let lengths = match arm_of(state, defs, formation) {
            Arm::Ships => sea_ways(state, defs, from),
            Arm::Armies => {
                let open = open_to(state, formations.country[formation]);
                shortest_ways(state, defs, from, |link, sea| {
                    let def = &defs.scenario.links[link];
                    let blocked = sea && state.links.open[link] <= 0.0;
                    let passable = open[def.from] && open[def.to] && !blocked;
                    passable.then(|| f64::from(economy::transit_days(defs, link)))
                })
            }
        };
        Ok(Self {
            state,
            defs,
            formation,
            lengths,
        })
    }

    /// Days until it arrives if it leaves now.
    pub(crate) fn days_to(&self, node: NodeId) -> Result<u64, CommandRejection> {
        let (state, defs, formation) = (self.state, self.defs, self.formation);
        if state.forces.formations.node[formation] == node {
            return Err(CommandRejection::AlreadyThere);
        }
        let way = self.lengths[node];
        if arm_of(state, defs, formation) == Arm::Ships {
            return sail(state, defs, formation, way);
        }
        if way.is_finite() {
            Ok(way.ceil() as u64)
        } else {
            Err(CommandRejection::NoWay)
        }
    }
}

/// Days until a formation that leaves now reaches a node.
pub(crate) fn plan_move(
    state: &State,
    defs: &Defs,
    formation: FormationId,
    to: NodeId,
) -> Result<u64, CommandRejection> {
    Ways::new(state, defs, formation)?.days_to(to)
}

/// Days that a fleet needs for a way of so many kilometers, if its coal lasts that far.
fn sail(
    state: &State,
    defs: &Defs,
    formation: FormationId,
    way: f64,
) -> Result<u64, CommandRejection> {
    if !way.is_finite() {
        return Err(CommandRejection::NoWay);
    }
    if way > explain_range(state, defs, formation, None) {
        return Err(CommandRejection::OutOfRange);
    }
    let design = state.forces.formations.design[formation];
    let speed = design::km_per_day(defs, &state.forces.designs.parts[design]);
    Ok((way / speed).ceil() as u64)
}

/// Kilometers by sea lanes from one port to each node.
fn sea_ways(state: &State, defs: &Defs, from: NodeId) -> IdVec<NodeId, f64> {
    shortest_ways(state, defs, from, |link, sea| {
        sea.then(|| defs.scenario.links[link].distance_km)
    })
}

/// Whether a fleet can reach a sea lane from its port, on the coal it has on board.
pub(crate) fn plan_patrol(
    state: &State,
    defs: &Defs,
    formation: FormationId,
    lane: LinkId,
) -> Result<(), CommandRejection> {
    let ways = sea_ways(state, defs, state.forces.formations.node[formation]);
    let def = &defs.scenario.links[lane];
    let way = ways[def.from].min(ways[def.to]);
    sail(state, defs, formation, way).map(|_| ())
}

/// The least sum of link lengths from one node to each. Links without a length cannot be used;
/// nodes that no way leads to are infinitely far.
fn shortest_ways(
    state: &State,
    defs: &Defs,
    from: NodeId,
    length: impl Fn(LinkId, bool) -> Option<f64>,
) -> IdVec<NodeId, f64> {
    let links = state.links.level.iter();
    let mut lengths: IdVec<LinkId, f64> = links.map(|_| f64::INFINITY).collect();
    for (link, sea) in economy::joined(defs, state) {
        lengths[link] = length(link, sea).unwrap_or(f64::INFINITY);
    }
    Graph::new(defs).nearest(from, |link| lengths[link])
}

/// An earlier command of the same day may have sent the formation elsewhere. Then it stays with
/// that one. A mission ends when it leaves.
pub(crate) fn order_move(state: &mut State, defs: &Defs, formation: FormationId, to: NodeId) {
    if let Ok(days) = plan_move(state, defs, formation, to) {
        let arrives = state.days_elapsed + days;
        state.forces.formations.voyage[formation] = Some(Voyage { to, arrives });
        state.forces.formations.mission[formation] = None;
    }
}

/// Whoever may no longer stay where it is goes to the nearest place that is open to it, whatever
/// is in the way and however little coal there is. If there is none, it is scattered, and has to
/// be raised again at the capital.
pub(super) fn withdraw(state: &mut State, defs: &Defs) {
    for formation in state.forces.formations.node.ids() {
        let formations = &state.forces.formations;
        let (from, country) = (formations.node[formation], formations.country[formation]);
        if formations.voyage[formation].is_some() || admits(state, from, country) {
            continue;
        }
        let open = open_to(state, country);
        let ways = match arm_of(state, defs, formation) {
            Arm::Ships => sea_ways(state, defs, from),
            Arm::Armies => shortest_ways(state, defs, from, |link, _| {
                Some(f64::from(economy::transit_days(defs, link)))
            }),
        };
        let havens = ways
            .ids()
            .filter(|node| ways[*node].is_finite() && open[*node]);
        let nearest = havens.min_by(|a, b| ways[*a].total_cmp(&ways[*b]));
        let days = nearest.map(|to| match arm_of(state, defs, formation) {
            Arm::Ships => {
                let design = formations.design[formation];
                ways[to] / design::km_per_day(defs, &state.forces.designs.parts[design])
            }
            Arm::Armies => ways[to],
        });
        let today = state.days_elapsed;
        let formations = &mut state.forces.formations;
        formations.mission[formation] = None;
        if let (Some(to), Some(days)) = (nearest, days) {
            let arrives = today + days.ceil() as u64;
            formations.voyage[formation] = Some(Voyage { to, arrives });
        } else {
            formations.node[formation] = defs.scenario.countries[country].capital;
            formations.strength[formation] = 0.0;
        }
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
    let afloat = f64::from(formations.count[formation]) * formations.strength[formation];
    if afloat <= 0.0 {
        return 0.0;
    }
    design::explain_range(defs, parts, tons / afloat, out)
}
