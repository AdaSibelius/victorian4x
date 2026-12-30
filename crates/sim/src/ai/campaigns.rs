//! Where a country at war sends its fleets and armies.

use defs::{
    Arm, CountryId, Defs, FormationId, FrontId, LinkId, Mission, NodeId, WarPhase, WorldCommand,
};

use super::order;
use crate::state::{Role, State};
use crate::{economy, forces, war};

/// An attack that a country could make with everything it has.
struct Target {
    front: FrontId,
    /// The lane that the armies cross, if they have to land.
    lane: Option<LinkId>,
}

pub(super) fn deploy(state: &mut State, defs: &Defs, country: CountryId) {
    let role = state.diplomacy.role_of(country);
    let role = role.filter(|role| {
        matches!(
            state.diplomacy.wars[role.war].phase,
            WarPhase::Fought { .. }
        )
    });
    let Some(role) = role else {
        call_home(state, defs, country);
        return;
    };
    rest(state, defs, country);
    let target = best_target(state, defs, country, role);
    let lane = target.as_ref().and_then(|target| target.lane);
    patrol(state, defs, country, role, lane);
    match target {
        Some(target) => attack(state, defs, country, role, target.front),
        None => defend(state, defs, country, role),
    }
}

/// In peace nobody has a mission, and whoever is abroad returns to the nearest node of its own
/// country, even from where a treaty lets it stay.
fn call_home(state: &mut State, defs: &Defs, country: CountryId) {
    let formations = &state.forces.formations;
    let ours = formations.country.ids();
    let ours: Vec<_> = ours
        .filter(|id| formations.country[*id] == country)
        .collect();
    for formation in ours {
        assign(state, defs, country, formation, None);
        let is_home = |node: &NodeId| state.nodes.owner[*node] == Some(country);
        if is_home(&state.forces.formations.node[formation]) {
            continue;
        }
        let homes = state.nodes.owner.ids().filter(is_home);
        let ways = homes.filter_map(|node| {
            let days = forces::plan_move(state, defs, formation, node).ok()?;
            Some((days, node))
        });
        if let Some((_, node)) = ways.min() {
            let command = WorldCommand::MoveFormation {
                country,
                formation,
                node,
            };
            order(state, defs, command);
        }
    }
}

/// Whoever is too weak to fight gets no mission, since only those without one recover. Armies do so
/// in the capital, where there is more to equip them with than behind most fronts.
fn rest(state: &mut State, defs: &Defs, country: CountryId) {
    for arm in [Arm::Ships, Arm::Armies] {
        let fit = fit(state, defs, country, arm);
        let formations = &state.forces.formations;
        let ours = formations.country.ids();
        let ours = ours.filter(|id| formations.country[*id] == country);
        let weak = ours.filter(|id| forces::arm_of(state, defs, *id) == arm && !fit.contains(id));
        let weak: Vec<_> = weak.collect();
        for formation in &weak {
            assign(state, defs, country, *formation, None);
        }
        if arm == Arm::Armies {
            let capital = defs.scenario.countries[country].capital;
            gather(state, defs, country, &weak, capital);
        }
    }
}

/// Whether a fleet or army has a mission now.
fn assign(
    state: &mut State,
    defs: &Defs,
    country: CountryId,
    formation: FormationId,
    mission: Option<Mission>,
) -> bool {
    if state.forces.formations.mission[formation] == mission {
        return true;
    }
    let command = WorldCommand::SetMission {
        country,
        formation,
        mission,
    };
    order(state, defs, command)
}

/// Fleets or armies that are strong enough to fight.
fn fit(state: &State, defs: &Defs, country: CountryId, arm: Arm) -> Vec<FormationId> {
    let formations = &state.forces.formations;
    let fit = |id: &FormationId| {
        formations.country[*id] == country
            && formations.strength[*id] >= defs.ai.campaigns.fit_to_fight
            && forces::arm_of(state, defs, *id) == arm
    };
    formations.country.ids().filter(fit).collect()
}

fn power(state: &State, defs: &Defs, formations: &[FormationId]) -> f64 {
    let each = formations.iter();
    each.map(|id| forces::explain_power(state, defs, *id, None))
        .sum()
}

/// Open fronts of a war.
fn fronts(state: &State, role: Role) -> Vec<FrontId> {
    let fronts = &state.diplomacy.fronts;
    let ours = |id: &FrontId| fronts[*id].open && fronts[*id].war == role.war;
    fronts.ids().filter(ours).collect()
}

/// Whether an army is at a node, on its way there, or could set out for it today.
fn reaches(state: &State, defs: &Defs, army: FormationId, node: NodeId) -> bool {
    let formations = &state.forces.formations;
    match formations.voyage[army] {
        Some(voyage) => voyage.to == node,
        None => formations.node[army] == node || forces::plan_move(state, defs, army, node).is_ok(),
    }
}

/// The front where the armies that can get there have the best chance, if they have a good one
/// anywhere. What the war is about comes first.
fn best_target(state: &State, defs: &Defs, country: CountryId, role: Role) -> Option<Target> {
    let armies = fit(state, defs, country, Arm::Armies);
    let fleets = power(state, defs, &fit(state, defs, country, Arm::Ships));
    let demands = state.diplomacy.wars[role.war].sides[role.side].demands();
    let mut best: Option<((bool, f64), Target)> = None;
    for front in fronts(state, role) {
        let found = &state.diplomacy.fronts[front];
        let at_sea = defs.link_modes[defs.scenario.links[found.link].mode].sea;
        let base = found.ends[role.side];
        let near = armies.iter().copied();
        let near: Vec<_> = near.filter(|a| reaches(state, defs, *a, base)).collect();
        let mut attack = power(state, defs, &near);
        if at_sea {
            let left = fleets
                - power(
                    state,
                    defs,
                    &war::patrols(state, role.war, 1 - role.side, found.link),
                );
            let control = left / war::power_to_close(defs, found.link);
            attack *= defs.diplomacy.fronts.landing * control.clamp(0.0, 1.0);
        }
        let defense = war::explain_defense(state, defs, front, 1 - role.side, None);
        if attack <= 0.0 || attack < defense * defs.ai.campaigns.attack_margin {
            continue;
        }
        let is_goal = demands
            .iter()
            .any(|d| d.node() == Some(found.ends[1 - role.side]));
        let merit = (is_goal, attack / defense.max(f64::MIN_POSITIVE));
        let better =
            |(goal, odds): &(bool, f64)| goal.cmp(&merit.0).then(odds.total_cmp(&merit.1)).is_lt();
        if best.as_ref().is_none_or(|(merit, _)| better(merit)) {
            let lane = at_sea.then_some(found.link);
            best = Some((merit, Target { front, lane }));
        }
    }
    best.map(|(_, target)| target)
}

/// Fleets go where the armies want to land, and then to the shortest lanes to enemy ports, until
/// each of them is closed. They keep away from lanes where the enemy is stronger than all of them.
fn patrol(state: &mut State, defs: &Defs, country: CountryId, role: Role, landing: Option<LinkId>) {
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
        let first = (landing == Some(*b)).cmp(&(landing == Some(*a)));
        first.then(war::power_to_close(defs, *a).total_cmp(&war::power_to_close(defs, *b)))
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

/// Gather behind one front, and attack once enough armies are there.
fn attack(state: &mut State, defs: &Defs, country: CountryId, role: Role, front: FrontId) {
    let base = state.diplomacy.fronts[front].ends[role.side];
    let armies = fit(state, defs, country, Arm::Armies);
    gather(state, defs, country, &armies, base);
    let formations = &state.forces.formations;
    let there = |id: &FormationId| formations.node[*id] == base && formations.voyage[*id].is_none();
    let there: Vec<FormationId> = armies.into_iter().filter(there).collect();
    let share = power(state, defs, &there);
    let landing = defs.link_modes[defs.scenario.links[state.diplomacy.fronts[front].link].mode].sea;
    let share = if landing {
        share * defs.diplomacy.fronts.landing
    } else {
        share
    };
    let defense = war::explain_defense(state, defs, front, 1 - role.side, None);
    if share >= defense * defs.ai.campaigns.attack_margin {
        for army in there {
            assign(state, defs, country, army, Some(Mission::Front(front)));
        }
    }
}

/// Armies that are elsewhere set out for a node.
fn gather(
    state: &mut State,
    defs: &Defs,
    country: CountryId,
    armies: &[FormationId],
    node: NodeId,
) {
    for army in armies {
        if state.forces.formations.node[*army] != node {
            let command = WorldCommand::MoveFormation {
                country,
                formation: *army,
                node,
            };
            order(state, defs, command);
        }
    }
}

/// Stop attacks that lead nowhere, and stand behind the front where the enemy attacks the most.
fn defend(state: &mut State, defs: &Defs, country: CountryId, role: Role) {
    let armies = fit(state, defs, country, Arm::Armies);
    for army in &armies {
        assign(state, defs, country, *army, None);
    }
    let threats = fronts(state, role).into_iter().map(|front| {
        let attack = war::explain_attack(state, defs, front, 1 - role.side, None);
        (attack, state.diplomacy.fronts[front].ends[role.side])
    });
    let worst = threats
        .filter(|(attack, _)| *attack > 0.0)
        .max_by(|(a, _), (b, _)| a.total_cmp(b));
    if let Some((_, node)) = worst {
        gather(state, defs, country, &armies, node);
    }
}
