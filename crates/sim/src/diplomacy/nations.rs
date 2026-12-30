//! How the countries of the world compare, and which of them touch.

use std::collections::BTreeMap;

use defs::{CountryId, Defs, Pact};

use super::{Blocs, Standing};
use crate::economy;
use crate::state::State;
use crate::CommandRejection;

/// Looked up once for all that countries make of each other's offers on one day.
pub(crate) struct Nations {
    pub(super) standing: Standing,
    great: Vec<CountryId>,
    /// Pairs in either order that a road or a sea lane between ports joins, and whether a road does.
    neighbors: BTreeMap<[CountryId; 2], bool>,
}

impl Nations {
    pub(crate) fn new(state: &State, defs: &Defs) -> Self {
        let standing = Standing::new(state, defs);
        let mut neighbors = BTreeMap::new();
        for (link, sea) in economy::joined(defs, state) {
            let def = &defs.scenario.links[link];
            let ends = [def.from, def.to].map(|node| state.governor(node));
            if let [Some(a), Some(b)] = ends {
                for pair in [[a, b], [b, a]] {
                    *neighbors.entry(pair).or_default() |= !sea;
                }
            }
        }
        Self {
            great: standing.great_powers(defs),
            standing,
            neighbors,
        }
    }

    pub(crate) fn standing(&self) -> &Standing {
        &self.standing
    }

    /// Points for a pact between neighbors, if the two are any.
    pub(super) fn closeness(&self, defs: &Defs, countries: [CountryId; 2]) -> Option<f64> {
        let rules = &defs.diplomacy.blocs;
        let by_road = *self.neighbors.get(&countries)?;
        Some(match by_road {
            true => rules.neighbors,
            false => rules.overseas_neighbors,
        })
    }

    /// Whether the first country could lead the second by a pact of this kind, or sign any other.
    pub(crate) fn can_lead(
        &self,
        blocs: &Blocs,
        countries: [CountryId; 2],
        pact: Pact,
    ) -> Result<(), CommandRejection> {
        blocs.can_lead(countries, pact, |country| self.great.contains(&country))
    }
}
