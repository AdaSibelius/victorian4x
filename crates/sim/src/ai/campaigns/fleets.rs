//! What fleets do in a conflict.

use defs::{Arm, CountryId, Defs, LinkId, Mission};

use super::{assign, fit, power};
use crate::state::{Role, State};
use crate::{economy, forces, war};

/// Fleets go where armies want to land, first things first, and then to the shortest lanes to enemy
/// ports, until each of them is closed. They keep away from lanes where the enemy is stronger than all of them.
pub(super) fn patrol(
    state: &mut State,
    defs: &Defs,
    country: CountryId,
    role: Role,
    landings: &[LinkId],
) {
    let mut fleets = fit(state, defs, country, Arm::Ships);
    let enemies = state.diplomacy.wars[role.war].sides[1 - role.side]
        .members
        .clone();
    let enemy_port = |state: &State, lane: LinkId| {
        let def = &defs.scenario.links[lane];
        let holders = [def.from, def.to].map(|node| state.holder(node));
        holders
            .iter()
            .flatten()
            .any(|holder| enemies.contains(holder))
    };
    let mut lanes: Vec<LinkId> = economy::joined(defs, state)
        .into_iter()
        .filter(|(lane, sea)| *sea && enemy_port(state, *lane))
        .map(|(lane, _)| lane)
        .collect();
    lanes.sort_by(|a, b| {
        let turn = |lane: &LinkId| {
            let at = landings.iter().position(|landing| landing == lane);
            at.unwrap_or(landings.len())
        };
        turn(a)
            .cmp(&turn(b))
            .then(war::power_to_close(defs, *a).total_cmp(&war::power_to_close(defs, *b)))
    });
    for lane in lanes {
        let against = power(
            state,
            defs,
            &war::patrols(state, role.war, 1 - role.side, lane),
        );
        if power(state, defs, &fleets) <= against {
            continue;
        }
        let mut sent = 0.0;
        fleets.retain(|fleet| {
            let mission = Some(Mission::SeaLane(lane));
            let enough = sent >= against + war::power_to_close(defs, lane);
            if enough || !assign(state, defs, country, *fleet, mission) {
                return true;
            }
            sent += forces::explain_power(state, defs, *fleet, None);
            false
        });
    }
    for fleet in fleets {
        assign(state, defs, country, fleet, None);
    }
}
