//! What each world command requires and does.

use defs::{Defs, TechId, WorldCommand};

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
}

/// Commands are checked when submitted and applied by the next tick, before anything else in it.
pub(crate) fn check(
    state: &State,
    defs: &Defs,
    command: WorldCommand,
) -> Result<(), CommandRejection> {
    match command {
        WorldCommand::SetResearch { country, tech } => {
            if defs.scenario.countries.get(country).is_none() {
                return Err(CommandRejection::UnknownCountry);
            }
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
    }
}

/// `command` has passed [`check`].
pub(crate) fn apply(state: &mut State, command: WorldCommand) {
    match command {
        WorldCommand::SetResearch { country, tech } => {
            state.countries.research[country] = Some(tech);
        }
    }
}
