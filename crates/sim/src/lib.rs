//! Pure deterministic simulation core for Iron Ledger.

mod command;
mod economy;
mod envelope;
mod explain;
mod replay;
mod save;
mod state;
mod tick;

use std::sync::Arc;

use defs::{Defs, Interrupt, Snapshot, TickSpeed, WorldCommand};
use serde::Serialize;

pub use blake3::Hash;
pub use command::CommandRejection;
pub use envelope::FormatError;
pub use replay::{CommandLog, ReplayError};
pub use state::{
    Buildings, Countries, Depot, Duty, Goods, Ledger, Leg, Links, LoggedCommand, Market, Nodes,
    Parcel, Pops, Posting, Project, Run, Shipment, State, Traffic, Work,
};

/// The definitions of a campaign and its current state. Only [`World::submit`] and
/// [`World::tick_day`] change it.
#[derive(Clone, Debug, PartialEq)]
pub struct World {
    defs: Arc<Defs>,
    state: State,
}

impl World {
    /// The scenario of `defs` on its first day. `seed` decides every random event.
    pub fn new(defs: Arc<Defs>, seed: u64) -> Self {
        let state = State::from_scenario(&defs, seed);
        Self { defs, state }
    }

    pub fn defs(&self) -> &Arc<Defs> {
        &self.defs
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    /// Accept a command for the next tick and log it for replay, or refuse it.
    pub fn submit(&mut self, command: WorldCommand) -> Result<(), CommandRejection> {
        command::check(&self.state, &self.defs, command)?;
        self.state.commands.push(LoggedCommand {
            day: self.state.days_elapsed + 1,
            command,
        });
        Ok(())
    }

    /// Advance one day, returning the interrupt raised by it, if any.
    pub fn tick_day(&mut self) -> Option<Interrupt> {
        tick::tick_day(&mut self.state, &self.defs)
    }

    /// Identifies the complete state: equal states hash equally on every platform.
    pub fn state_hash(&self) -> Hash {
        blake3::hash(&to_bytes(&self.state))
    }

    /// `speed` belongs to whoever drives the world; it is passed through for display.
    pub fn snapshot(&self, speed: TickSpeed) -> Snapshot {
        Snapshot {
            date: self.state.date,
            days_elapsed: self.state.days_elapsed,
            speed,
            log: Arc::clone(&self.state.log),
        }
    }
}

/// Identifies the loaded definitions, ignoring comments and layout of their files.
pub fn defs_hash(defs: &Defs) -> Hash {
    blake3::hash(&to_bytes(defs))
}

/// The canonical encoding behind hashes, saves, and command logs.
fn to_bytes(value: &impl Serialize) -> Vec<u8> {
    postcard::to_allocvec(value).expect("I3: simulation types have a fixed, encodable shape")
}
