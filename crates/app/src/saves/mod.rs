//! Saved campaigns on disk. `sim` decides what a save contains, and this module where it is kept,
//! what it is called, and what the player hears when something goes wrong.

mod folder;
mod names;
mod worker;

use std::io;
use std::time::SystemTime;

use defs::{Date, Defs};
use sim::FormatError;

pub use folder::SaveFolder;
pub use names::{check_name, is_autosave, suggested_name};
pub use worker::{Event, Job, Kind, Wake, Worker};

use crate::maps::Map;

/// A file in the folder of saves.
#[derive(Clone, Debug, PartialEq)]
pub struct SaveEntry {
    pub name: String,
    pub written: SystemTime,
    pub bytes: u64,
    pub content: Content,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Content {
    /// Not read yet.
    Unknown,
    Campaign(Summary),
    Unreadable(Unreadable),
}

/// Tells one campaign from another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    /// "Nobody" when nobody plays.
    pub country: String,
    pub map: Map,
    pub date: Date,
}

impl Summary {
    pub fn of(defs: &Defs, date: Date) -> Self {
        let scenario = &defs.scenario;
        let player = scenario
            .player
            .map(|id| scenario.countries[id].name.clone());
        Self {
            country: player.unwrap_or_else(|| "Nobody".to_owned()),
            map: Map::of(scenario),
            date,
        }
    }
}

/// Why a file cannot be loaded.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Unreadable {
    #[error("Damaged, cannot be loaded")]
    Damaged,
    #[error("Made by a newer Iron Ledger (format {found}, this one reads up to {newest})")]
    Newer { found: u32, newest: u32 },
    #[error("Not a save of Iron Ledger")]
    NoSave,
    #[error("Cannot be read: {0}")]
    Disk(String),
}

impl Unreadable {
    /// What follows the name of the save.
    pub fn in_a_sentence(&self) -> String {
        match self {
            Self::Damaged => "is damaged".to_owned(),
            Self::Newer { found, newest } => format!(
                "was made by a newer Iron Ledger (format {found}, this one reads up to {newest})"
            ),
            Self::NoSave => "is not a save of Iron Ledger".to_owned(),
            Self::Disk(problem) => format!("cannot be read: {problem}"),
        }
    }

    /// What happened, and what the player can do.
    pub fn explanation(&self) -> &'static str {
        match self {
            Self::Damaged => {
                "Its content is not what was written, so part of it was lost or changed. \
                 Iron Ledger leaves the file as it is."
            }
            Self::Newer { .. } => "Update Iron Ledger to load it.",
            Self::NoSave => "Iron Ledger leaves the file as it is.",
            Self::Disk(_) => "Look at the file in Finder.",
        }
    }
}

impl From<FormatError> for Unreadable {
    fn from(error: FormatError) -> Self {
        match error {
            FormatError::WrongKind { .. } => Self::NoSave,
            FormatError::UnsupportedVersion { found, newest, .. } if found > newest => {
                Self::Newer { found, newest }
            }
            // No version 0 was ever written.
            FormatError::UnsupportedVersion { .. }
            | FormatError::Damaged { .. }
            | FormatError::Undecodable { .. } => Self::Damaged,
        }
    }
}

/// Why a campaign was not saved. Earlier files are as they were.
#[derive(Debug, thiserror::Error)]
pub enum SaveError {
    #[error("a save has that name already")]
    Exists,
    #[error("the simulation has stopped")]
    SimStopped,
    #[error("{}", disk_problem(.0))]
    Disk(#[from] io::Error),
}

fn disk_problem(error: &io::Error) -> String {
    match error.kind() {
        io::ErrorKind::StorageFull => "the disk is full".to_owned(),
        io::ErrorKind::PermissionDenied => "no permission for the folder of saves".to_owned(),
        _ => error.to_string(),
    }
}

#[cfg(test)]
pub mod tests;
