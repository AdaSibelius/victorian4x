//! What commands about designs, yards, fleets, and armies require.

use defs::{BuildingId, CountryId, Defs, DesignId, FormationId, NodeId, Parts};

use super::{controls, known_country, knows, CommandRejection};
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
    controls(state, defs, country, node)?;
    if state.forces.formations.country.get(formation) != Some(&country) {
        return Err(CommandRejection::UnknownFormation);
    }
    forces::plan_move(state, defs, formation, node).map(|_| ())
}
