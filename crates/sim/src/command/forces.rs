//! What commands about designs, yards, fleets, and armies require.

use defs::{
    Arm, BuildingId, CountryId, Defs, DesignId, FormationId, FrontId, Mission, NodeId, Parts,
};

use super::{controls, known_country, knows, CommandRejection};
use crate::diplomacy::admits;
use crate::forces;
use crate::state::State;

type Checked = Result<(), CommandRejection>;

pub(super) fn design(state: &State, defs: &Defs, country: CountryId, parts: &Parts) -> Checked {
    known_country(defs, country)?;
    forces::check_parts(defs, parts)?;
    let mut components = parts.iter().map(|part| &defs.components[part.component]);
    components.try_for_each(|component| knows(state, country, component.unlocked_by))
}

pub(super) fn order(
    state: &State,
    defs: &Defs,
    country: CountryId,
    building: BuildingId,
    design: DesignId,
    count: u16,
) -> Checked {
    let node = state.buildings.node.get(building);
    let node = *node.ok_or(CommandRejection::UnknownBuilding)?;
    controls(state, defs, country, node)?;
    let designs = &state.forces.designs;
    if designs.country.get(design) != Some(&country) {
        return Err(CommandRejection::UnknownDesign);
    }
    let arm = forces::check_parts(defs, &designs.parts[design])?;
    forces::can_build(state, defs, building, arm)?;
    if count == 0 {
        return Err(CommandRejection::NothingOrdered);
    }
    Ok(())
}

pub(super) fn movement(
    state: &State,
    defs: &Defs,
    country: CountryId,
    formation: FormationId,
    node: NodeId,
) -> Checked {
    known_country(defs, country)?;
    if state.nodes.owner.get(node).is_none() {
        return Err(CommandRejection::UnknownNode);
    }
    if !admits(state, node, country) {
        return Err(CommandRejection::NotInControl);
    }
    commands(state, country, formation)?;
    forces::plan_move(state, defs, formation, node).map(|_| ())
}

fn commands(state: &State, country: CountryId, formation: FormationId) -> Checked {
    match state.forces.formations.country.get(formation) {
        Some(owner) if *owner == country => Ok(()),
        _ => Err(CommandRejection::UnknownFormation),
    }
}

pub(super) fn mission(
    state: &State,
    defs: &Defs,
    country: CountryId,
    formation: FormationId,
    mission: Option<Mission>,
) -> Checked {
    known_country(defs, country)?;
    commands(state, country, formation)?;
    let Some(mission) = mission else {
        return Ok(());
    };
    let formations = &state.forces.formations;
    if formations.voyage[formation].is_some() {
        return Err(CommandRejection::UnderWay);
    }
    if formations.strength[formation] < defs.diplomacy.fronts.withdraws_at {
        return Err(CommandRejection::TooWeak);
    }
    match (mission, forces::arm_of(state, defs, formation)) {
        (Mission::Front(front), Arm::Armies) => {
            joins(state, country, front, formations.node[formation])
        }
        (Mission::SeaLane(lane), Arm::Ships) => {
            let link = defs.scenario.links.get(lane);
            let link = link.ok_or(CommandRejection::UnknownLink)?;
            if !defs.link_modes[link.mode].sea {
                return Err(CommandRejection::WrongMission);
            }
            forces::plan_patrol(state, defs, formation, lane)
        }
        _ => Err(CommandRejection::WrongMission),
    }
}

/// An army fights from the node on its own side of a front.
fn joins(state: &State, country: CountryId, front: FrontId, node: NodeId) -> Checked {
    let front = state.diplomacy.fronts.get(front).filter(|front| front.open);
    let front = front.ok_or(CommandRejection::UnknownFront)?;
    match state.diplomacy.wars[front.war].side_of(country) {
        None => Err(CommandRejection::UnknownFront),
        Some(side) if front.ends[side] != node => Err(CommandRejection::FrontElsewhere),
        Some(_) => Ok(()),
    }
}
