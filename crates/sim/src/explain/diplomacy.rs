//! Derivations of what countries think of each other.

use defs::{CountryId, Demand, Demands, Pact, Term};

use crate::diplomacy::{Blocs, Nations};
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
        let nations = Nations::new(&self.state, &self.defs);
        let countries = [country, partner];
        diplomacy::explain_acceptance(&self.state, &self.defs, &nations, countries, pact, out)
    }

    /// Points for or against offering `follower` a pact that `leader` leads, as `leader` sees it.
    /// From 0 on, a country that nobody plays offers it.
    pub fn explain_bloc_wish(
        &self,
        leader: CountryId,
        follower: CountryId,
        pact: Pact,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let (state, defs) = (&self.state, &self.defs);
        let nations = Nations::new(state, defs);
        let relations = diplomacy::explain_relations(state, defs, leader, follower, None);
        let countries = [leader, follower];
        diplomacy::explain_wish_from(state, defs, &nations, countries, pact, relations, out)
    }

    /// Whether two countries could make such a pact, if both sign it. In a bloc the first one leads.
    pub fn could_agree(&self, leader: CountryId, follower: CountryId, pact: Pact) -> bool {
        let nations = Nations::new(&self.state, &self.defs);
        let blocs = Blocs::new(&self.state);
        leader != follower
            && nations
                .could_agree(&blocs, [leader, follower], pact)
                .is_ok()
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
