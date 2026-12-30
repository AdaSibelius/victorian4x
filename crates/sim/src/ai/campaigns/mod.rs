//! Where a country in a conflict sends its fleets and armies.

mod armies;
mod fleets;

use defs::{Arm, CountryId, Defs, FormationId, LinkId, Mission, NodeId, WarPhase, WorldCommand};

use super::order;
use crate::forces;
use crate::state::State;

/// In war, as many attacks as the armies can win at once, and defense with the rest. Before it, a
/// show of force off the coast of those of whom something is demanded.
pub(super) fn deploy(state: &mut State, defs: &Defs, country: CountryId) {
    let Some(role) = state.diplomacy.role_of(country) else {
        call_home(state, defs, country);
        return;
    };
    let conflict = &state.diplomacy.wars[role.war];
    if !matches!(conflict.phase, WarPhase::Fought { .. }) {
        let demands_something = !conflict.sides[role.side].claims.is_empty();
        call_home(state, defs, country);
        if demands_something {
            fleets::patrol(state, defs, country, role, &[]);
        }
        return;
    }
    rest(state, defs, country);
    let attacks = armies::plan(state, defs, country, role);
    let landings: Vec<LinkId> = attacks.iter().filter_map(|attack| attack.lane).collect();
    fleets::patrol(state, defs, country, role, &landings);
    for attack in &attacks {
        armies::carry_out(state, defs, country, role, attack);
    }
    armies::defend(state, defs, country, role, &attacks);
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
        let Ok(ways) = forces::Ways::new(state, defs, formation) else {
            continue;
        };
        let homes = state.nodes.owner.ids().filter(is_home);
        let ways = homes.filter_map(|node| Some((ways.days_to(node).ok()?, node)));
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
            armies::gather(state, defs, country, &weak, capital);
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
