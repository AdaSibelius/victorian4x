//! What the player has chosen on the start screen so far.

use std::hash::{BuildHasher as _, Hasher as _};
use std::sync::Arc;

use defs::{CountryId, Defs, DefsError};

use crate::campaign::Setup;
use crate::maps::{openings, Map, Opening};

pub struct StartScreen {
    pub maps: Vec<Choice>,
    /// Index of the chosen one.
    pub map: usize,
    pub find: String,
    /// As it was typed.
    pub seed: String,
}

/// A map, and the country chosen on it.
pub struct Choice {
    pub map: Map,
    pub defs: Arc<Defs>,
    pub openings: Vec<Opening>,
    pub country: Option<CountryId>,
}

impl StartScreen {
    pub fn load() -> Result<Self, DefsError> {
        let maps = Map::ALL.into_iter().map(|map| Ok((map, map.load()?)));
        Ok(Self::new(maps.collect::<Result<_, DefsError>>()?))
    }

    pub fn new(maps: Vec<(Map, Defs)>) -> Self {
        let maps = maps.into_iter().map(|(map, defs)| {
            let defs = Arc::new(defs);
            Choice {
                map,
                openings: openings(&defs),
                country: defs.scenario.player,
                defs,
            }
        });
        Self {
            maps: maps.collect(),
            map: 0,
            find: String::new(),
            seed: random_seed(),
        }
    }

    pub fn chosen(&self) -> &Choice {
        &self.maps[self.map]
    }

    pub fn choose_another_seed(&mut self) {
        self.seed = random_seed();
    }

    /// The new campaign, unless the seed is no number.
    pub fn setup(&self, player: Option<CountryId>) -> Option<Setup> {
        Some(Setup {
            defs: Arc::clone(&self.chosen().defs),
            player,
            seed: self.seed.trim().parse().ok()?,
        })
    }
}

/// Six digits are easy to write down. The standard library draws new keys for each hasher.
fn random_seed() -> String {
    let drawn = std::hash::RandomState::new().build_hasher().finish();
    (100_000 + drawn % 900_000).to_string()
}
