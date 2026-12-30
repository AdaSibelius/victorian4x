//! How the countries of the world compare, and which of them touch.

use std::collections::BTreeMap;

use defs::{CountryId, Defs, Pact};

use super::frontiers::Frontiers;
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
    pub(super) frontiers: Frontiers,
}

impl Nations {
    pub(crate) fn new(state: &State, defs: &Defs) -> Self {
        let standing = Standing::new(state, defs);
        let mut neighbors = BTreeMap::new();
        let joined = economy::joined(defs, state);
        for (link, sea) in &joined {
            let def = &defs.scenario.links[*link];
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
            frontiers: Frontiers::new(state, defs, &joined),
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

    pub(crate) fn great_powers(&self) -> &[CountryId] {
        &self.great
    }

    /// Fighting power of all fleets of a country.
    pub(crate) fn fleets(&self, country: CountryId) -> f64 {
        self.standing.fleets(country)
    }

    /// Whether two countries could sign a pact of this kind, which the first one leads if it is a
    /// bloc.
    pub(crate) fn could_agree(
        &self,
        blocs: &Blocs,
        countries: [CountryId; 2],
        pact: Pact,
    ) -> Result<(), CommandRejection> {
        let has_nothing = |country: &CountryId| !self.frontiers.is_open_to(*country);
        if pact == Pact::Partition && countries.iter().any(has_nothing) {
            return Err(CommandRejection::NothingToDivide);
        }
        blocs.can_lead(countries, pact, |country| self.great.contains(&country))
    }
}
