//! Commands sent from a driver (UI) to the simulation thread.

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
