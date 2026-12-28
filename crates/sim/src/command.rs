//! What each world command requires and does.

use defs::{BuildingTypeId, CountryId, Defs, MethodId, NodeId, TechId, WorldCommand};

use crate::economy;
use crate::state::State;

/// Why the world refused a command. The world is unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum CommandRejection {
    #[error("there is no such country")]
    UnknownCountry,
    #[error("there is no such tech")]
    UnknownTech,
    #[error("the country already knows this tech")]
    AlreadyKnown,
    #[error("the country must first know tech number {}", .0 .0)]
    MissingPrerequisite(TechId),
    #[error("there is no such node")]
    UnknownNode,
    #[error("there is no such building")]
    UnknownBuilding,
    #[error("there is no such building type")]
    UnknownBuildingType,
    #[error("the country does not control this node")]
    NotInControl,
    #[error("the building cannot use this method")]
    MethodNotOffered,
    #[error("this needs tech number {}", .0 .0)]
    MissingTech(TechId),
}

/// Commands are checked when submitted and applied by the next tick, before anything else in it.
pub(crate) fn check(
    state: &State,
    defs: &Defs,
    command: WorldCommand,
) -> Result<(), CommandRejection> {
    match command {
        WorldCommand::SetResearch { country, tech } => {
            known_country(defs, country)?;
            let def = defs.techs.get(tech).ok_or(CommandRejection::UnknownTech)?;
            let known = &state.countries.techs[country];
            if known.contains(&tech) {
                return Err(CommandRejection::AlreadyKnown);
            }
            match def.requires.iter().find(|id| !known.contains(id)) {
                Some(missing) => Err(CommandRejection::MissingPrerequisite(*missing)),
                None => Ok(()),
            }
        }
        WorldCommand::Build {
            country,
            node,
            building,
        } => {
            controls(state, defs, country, node)?;
            if defs.buildings.get(building).is_none() {
                return Err(CommandRejection::UnknownBuildingType);
            }
            method_to_build(state, defs, country, node, building).map(|_| ())
        }
        WorldCommand::SetMethod {
            country,
            building,
            method,
        } => {
            let node = state.buildings.node.get(building);
            let node = *node.ok_or(CommandRejection::UnknownBuilding)?;
            controls(state, defs, country, node)?;
            let offered = &defs.buildings[state.buildings.building_type[building]].methods;
            if !offered.contains(&method) {
                return Err(CommandRejection::MethodNotOffered);
            }
            unlocked(state, defs, country, method)
        }
    }
}

fn known_country(defs: &Defs, country: CountryId) -> Result<(), CommandRejection> {
    let def = defs.scenario.countries.get(country);
    def.map(|_| ()).ok_or(CommandRejection::UnknownCountry)
}

fn controls(
    state: &State,
    defs: &Defs,
    country: CountryId,
    node: NodeId,
) -> Result<(), CommandRejection> {
    known_country(defs, country)?;
    match state.nodes.owner.get(node) {
        None => Err(CommandRejection::UnknownNode),
        Some(owner) if *owner != Some(country) => Err(CommandRejection::NotInControl),
        Some(_) => Ok(()),
    }
}

fn unlocked(
    state: &State,
    defs: &Defs,
    country: CountryId,
    method: MethodId,
) -> Result<(), CommandRejection> {
    match defs.methods[method].unlocked_by {
        Some(tech) if !state.countries.techs[country].contains(&tech) => {
            Err(CommandRejection::MissingTech(tech))
        }
        _ => Ok(()),
    }
}

/// An expansion is equipped for the method in use; a new building for the first one listed
/// that the country can use.
fn method_to_build(
    state: &State,
    defs: &Defs,
    country: CountryId,
    node: NodeId,
    building_type: BuildingTypeId,
) -> Result<MethodId, CommandRejection> {
    if let Some(building) = state.building_at(node, building_type) {
        return Ok(state.buildings.method[building]);
    }
    let methods = &defs.buildings[building_type].methods;
    let usable = |method: &&MethodId| unlocked(state, defs, country, **method).is_ok();
    match methods.iter().find(usable) {
        Some(method) => Ok(*method),
        None => Err(unlocked(state, defs, country, methods[0])
            .expect_err("a method that cannot be used has a reason")),
    }
}

/// `command` has passed [`check`].
pub(crate) fn apply(state: &mut State, defs: &Defs, command: WorldCommand) {
    match command {
        WorldCommand::SetResearch { country, tech } => {
            state.countries.research[country] = Some(tech);
        }
        WorldCommand::Build {
            country,
            node,
            building,
        } => {
            let method = method_to_build(state, defs, country, node, building)
                .expect("I2: a checked command stays valid until the next tick");
            economy::queue_construction(state, defs, node, building, method);
        }
        WorldCommand::SetMethod {
            building, method, ..
        } => {
            let current = state.buildings.method[building];
            state.buildings.pending[building] = (method != current).then_some(method);
        }
    }
}
