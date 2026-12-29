//! Derivations of what yards do and how fleets and armies are supplied. Numbers of a design need
//! no world: see [`crate::explain_design`].

use defs::{BuildingId, CountryId, FormationId, GoodId, Term};

use crate::{forces, World};

impl World {
    /// Tons of ships a shipyard builds in a day, or soldiers an arsenal equips, by its last week
    /// of work. 0 for other buildings.
    pub fn explain_yard_work(&self, yard: BuildingId, out: Option<&mut Vec<Term>>) -> f64 {
        forces::explain_work(&self.state, &self.defs, yard, out)
    }

    /// Fighting power of all fleets and armies of a country.
    pub fn explain_national_power(&self, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
        forces::explain_national_power(&self.state, &self.defs, country, out)
    }

    /// How fit for service a fleet or army is, from 0 to 1.
    pub fn explain_readiness(&self, formation: FormationId, out: Option<&mut Vec<Term>>) -> f64 {
        forces::explain_readiness(&self.state, &self.defs, formation, out)
    }

    /// Units of `good` that a fleet or army uses up in a week, the way it lives today.
    pub fn explain_upkeep(
        &self,
        formation: FormationId,
        good: GoodId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        forces::explain_upkeep(&self.state, &self.defs, formation, good, out)
    }

    /// Share of its stores or bunkers for `good` that a fleet or army has filled. 1 for a good
    /// that it does not use.
    pub fn explain_stores(
        &self,
        formation: FormationId,
        good: GoodId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        forces::explain_stores(&self.state, &self.defs, formation, good, out)
    }

    /// Kilometers that a fleet can sail with the coal it has on board. 0 for armies.
    pub fn explain_range(&self, formation: FormationId, out: Option<&mut Vec<Term>>) -> f64 {
        forces::explain_range(&self.state, &self.defs, formation, out)
    }
}
