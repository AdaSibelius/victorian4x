//! Command logs: the inputs of a run, enough to repeat it exactly.

use std::sync::Arc;

use defs::Defs;
use serde::{Deserialize, Serialize};

use crate::envelope::{Format, FormatError};
use crate::state::LoggedCommand;
use crate::{defs_hash, CommandRejection, Hash, World};

const COMMAND_LOG: Format = Format {
    kind: "command log",
    magic: *b"ILCL",
    version: 1,
};

/// Pacing commands are not [`defs::WorldCommand`]s, so they cannot appear here (ADR-012).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandLog {
    /// The definitions the run used. Commands refer to them by position.
    defs_hash: [u8; blake3::OUT_LEN],
    seed: u64,
    /// Ticks in the run.
    days: u64,
    commands: Vec<LoggedCommand>,
    /// The state hash the run ended with.
    final_hash: [u8; blake3::OUT_LEN],
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ReplayError {
    #[error("the command log was recorded with different definitions")]
    OtherDefinitions,
    #[error("the command for day {day} was refused")]
    Rejected { day: u64, source: CommandRejection },
    #[error("the command log is out of order at day {day}")]
    OutOfOrder { day: u64 },
    #[error("the replay ended with state {actual}, but the recorded run ended with {recorded}")]
    Diverged { recorded: Hash, actual: Hash },
}

impl World {
    /// The run so far, from the first day.
    pub fn command_log(&self) -> CommandLog {
        CommandLog {
            defs_hash: defs_hash(&self.defs).into(),
            seed: self.state.seed,
            days: self.state.days_elapsed,
            commands: self.state.commands.clone(),
            final_hash: self.state_hash().into(),
        }
    }
}

impl CommandLog {
    pub fn to_bytes(&self) -> Vec<u8> {
        COMMAND_LOG.seal(self)
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, FormatError> {
        let (_version_1, payload) = COMMAND_LOG.open(bytes)?;
        COMMAND_LOG.decode(payload)
    }

    /// Repeat the run and check that it ends in the recorded state.
    pub fn replay(&self, defs: Arc<Defs>) -> Result<World, ReplayError> {
        if defs_hash(&defs) != self.defs_hash {
            return Err(ReplayError::OtherDefinitions);
        }
        let mut world = World::new(defs, self.seed);
        let mut commands = self.commands.iter().peekable();
        // One day past the end: those commands were accepted but still waiting for their tick.
        for day in 1..=self.days + 1 {
            while let Some(logged) = commands.next_if(|logged| logged.day == day) {
                world
                    .submit(logged.command)
                    .map_err(|source| ReplayError::Rejected { day, source })?;
            }
            if day <= self.days {
                world.tick_day();
            }
        }
        if let Some(logged) = commands.next() {
            return Err(ReplayError::OutOfOrder { day: logged.day });
        }
        let (recorded, actual) = (Hash::from(self.final_hash), world.state_hash());
        if actual != recorded {
            return Err(ReplayError::Diverged { recorded, actual });
        }
        Ok(world)
    }
}

#[cfg(test)]
mod tests {
    use defs::{CountryId, Date, TechId, WorldCommand};

    use super::*;

    fn empty_defs() -> Arc<Defs> {
        Arc::new(Defs::empty(Date::CAMPAIGN_START))
    }

    /// A ten-day run without commands.
    fn log() -> CommandLog {
        let mut world = World::new(empty_defs(), 42);
        for _ in 0..10 {
            world.tick_day();
        }
        world.command_log()
    }

    #[test]
    fn a_replay_that_ends_in_another_state_is_reported() {
        let mut log = log();
        log.seed += 1;
        let result = log.replay(empty_defs());
        assert!(matches!(result, Err(ReplayError::Diverged { .. })));
    }

    #[test]
    fn a_logged_command_the_world_refuses_is_reported() {
        let mut log = log();
        let (country, tech) = (CountryId(0), TechId(0));
        let command = WorldCommand::SetResearch { country, tech };
        log.commands.push(LoggedCommand { day: 5, command });
        let source = CommandRejection::UnknownCountry;
        assert_eq!(
            log.replay(empty_defs()),
            Err(ReplayError::Rejected { day: 5, source })
        );
        // No tick would ever apply a command dated after the run.
        log.commands[0].day = 12;
        assert_eq!(
            log.replay(empty_defs()),
            Err(ReplayError::OutOfOrder { day: 12 })
        );
    }
}
