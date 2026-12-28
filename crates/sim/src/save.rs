//! Saved campaigns.
//!
//! A save holds the definitions next to the state. State refers to definitions by position, so
//! an edited data directory would otherwise change what an old save means.
//!
//! To change the shape of [`State`] or [`Defs`]: raise `version`, keep the old types under a
//! versioned name, convert them in [`World::load`], and add a fixture of the old version.

use std::sync::Arc;

use defs::Defs;
use serde::{Deserialize, Serialize};

use crate::envelope::{Format, FormatError};
use crate::state::State;
use crate::World;

const SAVE: Format = Format {
    kind: "save",
    magic: *b"ILSV",
    version: 1,
};

/// Written from borrowed parts, read as owned ones.
#[derive(Serialize, Deserialize)]
struct Contents<D, S> {
    defs: D,
    state: S,
}

impl World {
    pub fn save(&self) -> Vec<u8> {
        SAVE.seal(&Contents {
            defs: self.defs(),
            state: &self.state,
        })
    }

    /// Continue a saved campaign with the definitions it was started with.
    pub fn load(bytes: &[u8]) -> Result<Self, FormatError> {
        let (_version_1, payload) = SAVE.open(bytes)?;
        let contents: Contents<Defs, State> = SAVE.decode(payload)?;
        Ok(Self {
            defs: Arc::new(contents.defs),
            state: contents.state,
        })
    }
}
