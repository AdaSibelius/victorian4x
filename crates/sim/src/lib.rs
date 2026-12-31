//! Pure deterministic simulation core for Iron Ledger.

mod ai;
mod command;
mod dice;
mod diplomacy;
mod economy;
mod envelope;
mod explain;
mod forces;
mod government;
mod graph;
mod overview;
mod replay;
mod save;
mod state;
mod tick;
mod war;

use std::sync::Arc;

use defs::{Defs, Interrupt, WorldCommand};
use serde::Serialize;

pub use blake3::Hash;
pub use command::CommandRejection;
pub use defs::DesignFlaw;
pub use envelope::FormatError;
pub use forces::explain_design;
pub use overview::Overview;
pub use replay::{CommandLog, ReplayError};
pub use state::{
    Accounts, Averages, Bank, Buildings, Census, Charter, Colony, ColonyMonth, Companies,
    Countries, Depot, Designs, Diplomacy, Duty, Forces, Formations, Front, Goods, Haulage, Ledger,
    Leg, Links, Livings, Loan, LoggedCommand, Market, Mood, Nodes, Parcel, Pops, Project,
    PublicDebt, Research, Role, Run, Savings, Shipment, Side, Site, Source, Standing, State,
    Supply, SupplyDay, Traffic, Treaty, TreatyPhase, TreatyTerms, UnitOrder, Unpaid, Voyage, War,
    WarPhase,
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
}

/// Identifies the loaded definitions, ignoring comments and layout of their files.
pub fn defs_hash(defs: &Defs) -> Hash {
    blake3::hash(&to_bytes(defs))
}

/// The canonical encoding behind hashes, saves, and command logs.
fn to_bytes(value: &impl Serialize) -> Vec<u8> {
    postcard::to_allocvec(value).expect("I3: simulation types have a fixed, encodable shape")
}
