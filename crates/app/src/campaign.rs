//! A running campaign: its definitions, its simulation thread, and whether it has changed since it
//! was last saved.

use std::sync::Arc;

use anyhow::Context as _;
use crossbeam_channel::Receiver;
use defs::{Command, CountryId, Defs, Snapshot};
use runner::{Runner, SimStopped};
use sim::World;

/// What the player has chosen for a new campaign.
#[derive(Clone, Debug, PartialEq)]
pub struct Setup {
    pub defs: Arc<Defs>,
    /// `None` when nobody plays.
    pub player: Option<CountryId>,
    pub seed: u64,
}

impl Setup {
    pub fn world(self) -> World {
        let mut defs = Arc::unwrap_or_clone(self.defs);
        defs.scenario.player = self.player;
        World::new(Arc::new(defs), self.seed)
    }
}

pub struct Campaign {
    pub defs: Arc<Defs>,
    runner: Runner,
    /// The latest day that was read.
    day: u64,
    has_changed: bool,
    /// Whether the game saves it by itself.
    pub is_kept: bool,
}

impl Campaign {
    /// Takes a third of a second on Earth, which works out every figure for its first snapshot.
    /// `wake` tells the window that there is something new to read.
    pub fn run(world: World, wake: impl Fn() + Send + 'static) -> anyhow::Result<Self> {
        let defs = Arc::clone(world.defs());
        let day = world.state().days_elapsed;
        let runner = Runner::spawn(world, wake).context("starting the simulation thread")?;
        Ok(Self {
            defs,
            runner,
            day,
            has_changed: false,
            is_kept: true,
        })
    }

    pub fn snapshot(&mut self) -> Arc<Snapshot> {
        let snapshot = self.runner.snapshot();
        self.has_changed |= snapshot.days_elapsed != self.day;
        self.day = snapshot.days_elapsed;
        snapshot
    }

    pub fn has_crashed(&self) -> bool {
        self.runner.has_crashed()
    }

    pub fn send(&mut self, command: Command) -> Result<(), SimStopped> {
        self.has_changed |= matches!(command, Command::World(_));
        self.runner.send(command)
    }

    /// Whether the game should save it by itself: it would lose something otherwise.
    pub fn needs_saving(&self) -> bool {
        self.is_kept && self.has_changed
    }

    /// Ask for the bytes of a save. Call [`Campaign::not_saved`] if they never reach the disk.
    pub fn save(&mut self) -> Result<Receiver<Vec<u8>>, SimStopped> {
        let bytes = self.runner.save()?;
        self.has_changed = false;
        Ok(bytes)
    }

    pub fn not_saved(&mut self) {
        self.has_changed = true;
    }
}
