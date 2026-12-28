//! Derivations of what countries think of each other.

use defs::{CountryId, Pact, Term};

use crate::{diplomacy, World};

impl World {
    /// Points of relations between two countries, the same both ways. 0 is indifference.
    pub fn explain_relations(
        &self,
        a: CountryId,
        b: CountryId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        diplomacy::explain_relations(&self.state, &self.defs, a, b, out)
    }

    /// Points for or against a pact that `country` offers `partner`, as `partner` sees it. From 0
    /// on, it is worth signing.
    pub fn explain_treaty_acceptance(
        &self,
        country: CountryId,
        partner: CountryId,
        pact: Pact,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        diplomacy::explain_acceptance(&self.state, &self.defs, [country, partner], pact, out)
    }
}
