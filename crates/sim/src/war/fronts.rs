//! Fronts between the nodes of enemies: who attacks, who holds, and how the line moves.

use defs::{Arm, Cause, Defs, FormationId, FrontId, Interrupt, LinkId, Mission, NodeId, Term};

use super::navy::explain_control;
use crate::economy;
use crate::explain::Sum;
use crate::forces;
use crate::state::{Front, State};

/// Close fronts whose ends are no longer under opposite sides, and open one wherever a link joins
/// nodes that are. By sea, that takes ports at both ends. Armies lose the fronts that closed.
pub(super) fn refresh(state: &mut State, defs: &Defs) {
    for id in state.diplomacy.fronts.ids() {
        let Front { war, ends, .. } = state.diplomacy.fronts[id];
        if state.diplomacy.fronts[id].open {
            state.diplomacy.fronts[id].open =
                opposed(state, ends).is_some_and(|(at_war, held)| at_war == war && held == ends);
        }
    }
    if state.diplomacy.fought().next().is_some() {
        open_new(state, defs);
    }
    let formations = &mut state.forces.formations;
    for mission in formations.mission.iter_mut() {
        if matches!(mission, Some(Mission::Front(id)) if !state.diplomacy.fronts[*id].open) {
            *mission = None;
        }
    }
}

/// The war over two nodes, and the nodes in the order of its sides.
fn opposed(state: &State, nodes: [NodeId; 2]) -> Option<(defs::WarId, [NodeId; 2])> {
    let holders = nodes.map(|node| state.holder(node));
    let [Some(a), Some(b)] = holders else {
        return None;
    };
    let war = state.diplomacy.war_between(a, b)?;
    let first = state.diplomacy.wars[war].side_of(a) == Some(0);
    let ends = if first { nodes } else { [nodes[1], nodes[0]] };
    Some((war, ends))
}

/// Armies prefer to march: a sea lane makes a front only where no other link does.
fn open_new(state: &mut State, defs: &Defs) {
    let mut links = economy::joined(defs, state);
    links.sort_by_key(|(_, sea)| *sea);
    for (link, _) in links {
        let def = &defs.scenario.links[link];
        let Some((war, ends)) = opposed(state, [def.from, def.to]) else {
            continue;
        };
        let mut fronts = state.diplomacy.fronts.iter();
        if fronts.any(|front| front.open && front.ends == ends) {
            continue;
        }
        state.diplomacy.fronts.push(Front {
            war,
            link,
            ends,
            position: 0.0,
            open: true,
        });
    }
}

/// Armies of one side that attack along a front, or that stand behind it without orders.
fn armies(
    state: &State,
    defs: &Defs,
    front: FrontId,
    side: usize,
    attack: bool,
) -> Vec<FormationId> {
    let Front { war, ends, .. } = state.diplomacy.fronts[front];
    let members = &state.diplomacy.wars[war].sides[side].members;
    let formations = &state.forces.formations;
    let orders = attack.then_some(Mission::Front(front));
    let there = |id: &FormationId| {
        formations.node[*id] == ends[side]
            && formations.voyage[*id].is_none()
            && formations.mission[*id] == orders
            && members.contains(&formations.country[*id])
            && forces::arm_of(state, defs, *id) == Arm::Armies
    };
    formations.node.ids().filter(there).collect()
}

fn is_landing(defs: &Defs, link: LinkId) -> bool {
    defs.link_modes[defs.scenario.links[link].mode].sea
}

/// Power with which one side attacks. Landings need control of the sea lane.
pub(crate) fn explain_attack(
    state: &State,
    defs: &Defs,
    front: FrontId,
    side: usize,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let Front { war, link, .. } = state.diplomacy.fronts[front];
    let mut sum = Sum::new(out);
    for army in armies(state, defs, front, side, true) {
        let power = forces::explain_power(state, defs, army, None);
        sum.add(Cause::Formation(army), power);
    }
    if is_landing(defs, link) && sum.total() > 0.0 {
        sum.scale(Cause::Landing, defs.diplomacy.fronts.landing);
        let control = explain_control(state, defs, war, side, link, None);
        sum.scale(Cause::SeaControl, control);
    }
    sum.total()
}

/// Power with which one side holds its end: every army there without orders elsewhere, and the
/// people themselves if the node is not occupied.
pub(crate) fn explain_defense(
    state: &State,
    defs: &Defs,
    front: FrontId,
    side: usize,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let node = state.diplomacy.fronts[front].ends[side];
    let mut sum = Sum::new(out);
    for attack in [true, false] {
        for army in armies(state, defs, front, side, attack) {
            let power = forces::explain_power(state, defs, army, None);
            sum.add(Cause::Formation(army), power);
        }
    }
    if state.governor(node).is_some() {
        sum.add(Cause::Militia(node), militia(state, defs, node));
    }
    sum.total()
}

fn militia(state: &State, defs: &Defs, node: NodeId) -> f64 {
    let pops = state.pops.node.ids();
    let here = pops.filter(|pop| state.pops.node[*pop] == node && !state.pops.enslaved[*pop]);
    let people: f64 = here.map(|pop| state.pops.size[pop]).sum();
    defs.diplomacy.fronts.militia_per_thousand * people / 1000.0
}

/// Share of the way between its nodes by which a front moves in a day, above 0 toward the second
/// side. Whoever attacks with more than the other side holds with moves it.
pub(crate) fn explain_advance(
    state: &State,
    defs: &Defs,
    front: FrontId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let speed = defs.diplomacy.fronts.advance_per_day;
    let mut sum = Sum::new(out);
    for (side, sign) in [(0, 1.0), (1, -1.0)] {
        let attack = explain_attack(state, defs, front, side, None);
        let defense = explain_defense(state, defs, front, 1 - side, None);
        if attack > defense {
            let all = attack + defense;
            sum.add(Cause::Attack, sign * speed * attack / all);
            sum.add(Cause::Defense, -sign * speed * defense / all);
        }
    }
    sum.total()
}

/// A day at one front: the line moves, everyone in the battle loses some strength, and a node
/// that the line reached falls to the country that holds the other end.
pub(super) fn fight(state: &mut State, defs: &Defs, id: FrontId) {
    let front = state.diplomacy.fronts[id].clone();
    let attack = [0, 1].map(|side| explain_attack(state, defs, id, side, None));
    if attack == [0.0, 0.0] {
        return;
    }
    let position = front.position + explain_advance(state, defs, id, None);
    let attacked = [attack[1] > 0.0, attack[0] > 0.0];
    let power = [0, 1].map(|side| {
        if attacked[side] {
            explain_defense(state, defs, id, side, None)
        } else {
            attack[side]
        }
    });
    let sides = [0, 1].map(|side| {
        let mut fighting = armies(state, defs, id, side, true);
        if attacked[side] {
            fighting.extend(armies(state, defs, id, side, false));
        }
        fighting
    });
    let rate = defs.diplomacy.fronts.losses_per_day;
    super::clash(state, defs, front.war, sides, power, rate);
    state.diplomacy.fronts[id].position = position.clamp(-1.0, 1.0);
    if position >= 1.0 {
        capture(state, front.ends[1], front.ends[0]);
    } else if position <= -1.0 {
        capture(state, front.ends[0], front.ends[1]);
    }
}

/// A node taken back from an occupier returns to its owner.
fn capture(state: &mut State, node: NodeId, from: NodeId) {
    let Some(victor) = state.holder(from) else {
        return;
    };
    let diplomacy = &mut state.diplomacy;
    let owner = state.nodes.owner[node].and_then(|owner| diplomacy.role_of(owner));
    if owner == diplomacy.role_of(victor) {
        diplomacy.occupied.remove(&node);
    } else {
        diplomacy.occupied.insert(node, victor);
    }
    state.report(Interrupt::NodeTaken { node, by: victor });
}
