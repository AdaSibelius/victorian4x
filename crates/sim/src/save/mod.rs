//! Saved campaigns.
//!
//! A save holds the definitions next to the state. State refers to definitions by position, so
//! an edited data directory would otherwise change what an old save means.
//!
//! To change the shape of [`State`] or [`Defs`]: raise `version`, keep the old types in a module
//! named after their version, convert them in [`World::load`], and add a fixture of the new
//! version.

mod v1;
mod v10;
mod v11;
mod v12;
mod v13;
mod v14;
mod v15;
mod v2;
mod v3;
mod v4;
mod v5;
mod v6;
mod v7;
mod v8;
mod v9;

use std::sync::Arc;

use defs::Defs;
use serde::{Deserialize, Serialize};

use crate::envelope::{Format, FormatError};
use crate::state::{Companies, State};
use crate::{economy, government, World};
use v1::ContentsV1;
use v10::{take_over_budgets, ContentsV10};
use v11::ContentsV11;
use v12::ContentsV12;
use v13::ContentsV13;
use v14::ContentsV14;
use v15::ContentsV15;
use v2::ContentsV2;
use v3::ContentsV3;
use v4::ContentsV4;
use v5::ContentsV5;
use v6::ContentsV6;
use v7::ContentsV7;
use v8::ContentsV8;
use v9::ContentsV9;

const SAVE: Format = Format {
    kind: "save",
    magic: *b"ILSV",
    version: 16,
};

/// Written from borrowed parts, read as owned ones.
#[derive(Serialize, Deserialize)]
struct Contents<D, S> {
    defs: D,
    state: S,
}

/// The world of a save from before version 5. Nobody had asked its interest groups, so they are asked
/// now.
fn revive(defs: Defs, mut state: State) -> World {
    take_over_budgets(&mut state.countries, &defs);
    government::count_politics(&mut state, &defs);
    World {
        defs: Arc::new(defs),
        state,
    }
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
        let (version, payload) = SAVE.open(bytes)?;
        let migrated = match version {
            1 => SAVE.decode(payload).map(ContentsV1::migrate),
            2 => SAVE.decode(payload).map(ContentsV2::migrate),
            3 => SAVE.decode(payload).map(ContentsV3::migrate),
            4 => SAVE.decode(payload).map(ContentsV4::migrate),
            5 => SAVE.decode(payload).map(ContentsV5::migrate),
            6 => SAVE.decode(payload).map(ContentsV6::migrate),
            7 => SAVE.decode(payload).map(ContentsV7::migrate),
            8 => SAVE.decode(payload).map(ContentsV8::migrate),
            9 => SAVE.decode(payload).map(ContentsV9::migrate),
            10 => SAVE.decode(payload).map(ContentsV10::migrate),
            11 => SAVE.decode(payload).map(ContentsV11::migrate),
            12 => return SAVE.decode(payload).map(ContentsV12::migrate),
            13 => return SAVE.decode(payload).map(ContentsV13::migrate),
            14 => return SAVE.decode(payload).map(ContentsV14::migrate),
            15 => return SAVE.decode(payload).map(ContentsV15::migrate),
            _ => {
                let contents: Contents<Defs, State> = SAVE.decode(payload)?;
                return Ok(Self {
                    defs: Arc::new(contents.defs),
                    state: contents.state,
                });
            }
        };
        migrated.map(Self::found_carriers)
    }

    /// Before version 12, there were no companies. Every country gets its carrier.
    fn found_carriers(mut self) -> Self {
        let owners = economy::owners_by_node(&self.state, &self.defs);
        self.state.companies = Companies::start(&self.defs, &owners);
        self
    }
}
