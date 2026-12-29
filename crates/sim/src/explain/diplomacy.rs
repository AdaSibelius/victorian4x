//! Derivations of what countries think of each other.

use defs::{CountryId, Demand, Demands, Pact, Term};

use crate::{diplomacy, war, World};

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

    /// Points for or against making demands of `target`, as `country` sees it. From 0 on, a
    /// country that nobody plays makes them.
    pub fn explain_threat(
        &self,
        country: CountryId,
        target: CountryId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        war::explain_threat(&self.state, &self.defs, country, target, out)
    }

    /// Points for or against granting `demands` to `country` without a war, as `target` sees it.
    /// From 0 on, a country that nobody plays gives in.
    pub fn explain_submission(
        &self,
        country: CountryId,
        target: CountryId,
        demands: &Demands,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        war::explain_submission(&self.state, &self.defs, [country, target], demands, out)
    }

    /// Points that granting `demand` to `country` costs `target` and its allies, in a play as in
    /// a peace.
    pub fn explain_demand_cost(
        &self,
        country: CountryId,
        target: CountryId,
        demand: Demand,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        war::explain_demand_cost(&self.state, &self.defs, [country, target], demand, out)
    }

    /// Everything that `country` could demand of `target` now, one by one.
    pub fn demandable(&self, country: CountryId, target: CountryId) -> Vec<Demand> {
        war::demandable(&self.state, &self.defs, [country, target])
    }
}
