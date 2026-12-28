//! Immutable view of the simulation, published to the UI.

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::{Date, TickSpeed};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub date: Date,
    /// Days simulated since the campaign start.
    pub days_elapsed: u64,
    pub speed: TickSpeed,
    /// Oldest first. Shared, so publishing a snapshot does not copy the log.
    pub log: Arc<Vec<LogEntry>>,
}

/// A simulation event that ends [`TickSpeed::RunToInterrupt`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Interrupt {
    NewYear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogEntry {
    pub date: Date,
    pub interrupt: Interrupt,
}
