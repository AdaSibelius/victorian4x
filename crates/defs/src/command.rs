//! Commands sent from a driver (UI, CLI) to the simulation.

use serde::{Deserialize, Serialize};

use crate::{BuildingId, BuildingTypeId, CountryId, MethodId, NodeId, TechId};

/// How fast the simulation thread advances days.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TickSpeed {
    Pause,
    X1,
    X2,
    X3,
    X4,
    X5,
    /// Tick without pacing until the next interrupt, then pause.
    RunToInterrupt,
}

impl TickSpeed {
    /// The player-facing speeds 1 to 5, slowest first.
    pub const NUMBERED: [Self; 5] = [Self::X1, Self::X2, Self::X3, Self::X4, Self::X5];
}

/// Pacing commands decide when days are ticked, never what a tick does, so they do not
/// belong in a replay log (ADR-012).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    SetSpeed(TickSpeed),
    /// Pause, or resume at the last numbered speed.
    TogglePause,
    /// Pause and advance exactly one day.
    StepDay,
}

/// Changes the world. Applied at the start of the next daily tick, and logged for replay.
/// Command logs and saves store the variant's position: add new variants at the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorldCommand {
    /// Choose the tech a country works on.
    SetResearch { country: CountryId, tech: TechId },
    /// Queue one level of a building at a node the country owns: a new building, or an
    /// expansion of the one standing there. The state pays for the materials.
    Build {
        country: CountryId,
        node: NodeId,
        building: BuildingTypeId,
    },
    /// Start buying the equipment for another method. The building switches once it has all of
    /// it. Naming the method in use calls off a switch that has not happened yet.
    SetMethod {
        country: CountryId,
        building: BuildingId,
        method: MethodId,
    },
}
