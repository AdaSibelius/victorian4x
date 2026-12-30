//! Where armies attack and where they defend, in as many places at once as there are armies for.

use defs::{Arm, CountryId, Defs, FormationId, FrontId, LinkId, Mission, NodeId, WorldCommand};

use super::{assign, fit, power};
use crate::ai::order;
use crate::forces::{self, Ways};
use crate::state::{Role, State};
use crate::war;

/// An attack, and the armies set aside for it.
pub(super) struct Attack {
    front: FrontId,
    /// The lane that the armies cross, if they have to land.
    pub(super) lane: Option<LinkId>,
    armies: Vec<FormationId>,
}

/// Open fronts of a war.
fn fronts(state: &State, role: Role) -> Vec<FrontId> {
    let fronts = &state.diplomacy.fronts;
    let ours = |id: &FrontId| fronts[*id].open && fronts[*id].war == role.war;
    fronts.ids().filter(ours).collect()
}

/// An army without an attack, and its ways. One that is under way has none.
struct Idle<'a> {
    army: FormationId,
    ways: Option<Ways<'a>>,
}

impl Idle<'_> {
    /// Days until it is at a node, if it is there, on its way, or could set out for it today.
    fn days_to(&self, state: &State, node: NodeId) -> Option<u64> {
        let formations = &state.forces.formations;
        match (formations.voyage[self.army], &self.ways) {
            (Some(voyage), _) => (voyage.to == node).then_some(0),
            _ if formations.node[self.army] == node => Some(0),
            (None, ways) => ways.as_ref()?.days_to(node).ok(),
        }
    }
}

/// One attack after the other, each where the armies that are left have the best chance, as long as
/// they have a good one anywhere. What the war is about comes first. Each takes the armies that need
/// the least time to get there, and no more than it takes to win.
pub(super) fn plan(state: &State, defs: &Defs, country: CountryId, role: Role) -> Vec<Attack> {
    let armies = fit(state, defs, country, Arm::Armies).into_iter();
    let mut armies: Vec<Idle<'_>> = armies
        .map(|army| Idle {
            army,
            ways: Ways::new(state, defs, army).ok(),
        })
        .collect();
    let mut fleets = power(state, defs, &fit(state, defs, country, Arm::Ships));
    let mut open = fronts(state, role);
    let mut attacks: Vec<Attack> = Vec::new();
    while let Some((attack, ships)) = best(state, defs, role, &open, &armies, fleets) {
        armies.retain(|idle| !attack.armies.contains(&idle.army));
        open.retain(|front| *front != attack.front);
        fleets -= ships;
        attacks.push(attack);
    }
    attacks
}

/// The best attack with these armies, and the fighting power of the fleets that it needs.
fn best(
    state: &State,
    defs: &Defs,
    role: Role,
    open: &[FrontId],
    armies: &[Idle<'_>],
    fleets: f64,
) -> Option<(Attack, f64)> {
    let demands = state.diplomacy.wars[role.war].sides[role.side].demands();
    let mut best: Option<((bool, f64), Attack, f64)> = None;
    for front in open.iter().copied() {
        let found = &state.diplomacy.fronts[front];
        let base = found.ends[role.side];
        let mut near: Vec<(u64, FormationId)> = armies
            .iter()
            .filter_map(|idle| Some((idle.days_to(state, base)?, idle.army)))
            .collect();
        near.sort_unstable();
        let near: Vec<FormationId> = near.into_iter().map(|(_, army)| army).collect();
        let (mut share, mut ships) = (1.0, 0.0);
        let at_sea = is_landing(state, defs, front);
        if at_sea {
            let enemy = war::patrols(state, role.war, 1 - role.side, found.link);
            let enemy = power(state, defs, &enemy);
            let to_close = war::power_to_close(defs, found.link);
            let control = ((fleets - enemy) / to_close).clamp(0.0, 1.0);
            share = defs.diplomacy.fronts.landing * control;
            ships = enemy + to_close * control;
        }
        let defense = war::explain_defense(state, defs, front, 1 - role.side, None);
        let needed = defense * defs.ai.campaigns.attack_margin;
        let attack = share * power(state, defs, &near);
        if attack <= 0.0 || attack < needed {
            continue;
        }
        let is_goal = demands
            .iter()
            .any(|d| d.node() == Some(found.ends[1 - role.side]));
        let merit = (is_goal, attack / defense.max(f64::MIN_POSITIVE));
        let better =
            |(goal, odds): &(bool, f64)| goal.cmp(&merit.0).then(odds.total_cmp(&merit.1)).is_lt();
        if best.as_ref().is_none_or(|(merit, _, _)| better(merit)) {
            let attack = Attack {
                front,
                lane: at_sea.then_some(found.link),
                armies: enough(state, defs, &near, share, needed),
            };
            best = Some((merit, attack, ships));
        }
    }
    best.map(|(_, attack, ships)| (attack, ships))
}

/// The first of these armies that together bring what an attack needs, and one more in reserve.
fn enough(
    state: &State,
    defs: &Defs,
    near: &[FormationId],
    share: f64,
    needed: f64,
) -> Vec<FormationId> {
    let mut brought = 0.0;
    let mut chosen = Vec::new();
    for army in near {
        chosen.push(*army);
        if brought >= needed && brought > 0.0 {
            break;
        }
        brought += share * forces::explain_power(state, defs, *army, None);
    }
    chosen
}

fn is_landing(state: &State, defs: &Defs, front: FrontId) -> bool {
    let link = state.diplomacy.fronts[front].link;
    defs.link_modes[defs.scenario.links[link].mode].sea
}

/// Gather behind the front, and attack once enough armies are there.
pub(super) fn carry_out(
    state: &mut State,
    defs: &Defs,
    country: CountryId,
    role: Role,
    attack: &Attack,
) {
    let front = attack.front;
    let base = state.diplomacy.fronts[front].ends[role.side];
    gather(state, defs, country, &attack.armies, base);
    let formations = &state.forces.formations;
    let there = |id: &FormationId| formations.node[*id] == base && formations.voyage[*id].is_none();
    let there: Vec<FormationId> = attack.armies.iter().copied().filter(there).collect();
    let share = match attack.lane {
        Some(_) => defs.diplomacy.fronts.landing,
        None => 1.0,
    };
    let defense = war::explain_defense(state, defs, front, 1 - role.side, None);
    if share * power(state, defs, &there) >= defense * defs.ai.campaigns.attack_margin {
        for army in there {
            assign(state, defs, country, army, Some(Mission::Front(front)));
        }
    }
}

/// Armies that are elsewhere set out for a node.
pub(super) fn gather(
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

/// Armies without an attack stop those that lead nowhere, and stand behind the front where the enemy
/// attacks the most.
pub(super) fn defend(
    state: &mut State,
    defs: &Defs,
    country: CountryId,
    role: Role,
    attacks: &[Attack],
) {
    let mut armies = fit(state, defs, country, Arm::Armies);
    armies.retain(|army| attacks.iter().all(|attack| !attack.armies.contains(army)));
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
