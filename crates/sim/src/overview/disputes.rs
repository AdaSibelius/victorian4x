//! What countries make of each other.

use defs::{CountryId, Demand, Demands, NodeId, Pact, Term};

use super::{Overview, Pair};
use crate::{diplomacy, war};

impl Overview<'_> {
    pub fn explain_treaty_acceptance(
        &self,
        country: CountryId,
        partner: CountryId,
        pact: Pact,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let countries = [country, partner];
        let relations = self.pairs[country][partner].relations;
        let (state, defs) = (&self.state, &self.defs);
        let nations = &self.nations;
        diplomacy::explain_acceptance_from(state, defs, nations, countries, pact, relations, out)
    }

    pub fn explain_bloc_wish(
        &self,
        leader: CountryId,
        follower: CountryId,
        pact: Pact,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let countries = [leader, follower];
        let relations = self.pairs[leader][follower].relations;
        let (state, defs) = (&self.state, &self.defs);
        let nations = &self.nations;
        diplomacy::explain_wish_from(state, defs, nations, countries, pact, relations, out)
    }

    pub fn could_agree(&self, leader: CountryId, follower: CountryId, pact: Pact) -> bool {
        let countries = [leader, follower];
        let blocs = self.customs.blocs();
        leader != follower && self.nations.could_agree(blocs, countries, pact).is_ok()
    }

    pub fn explain_threat(
        &self,
        country: CountryId,
        target: CountryId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let standoff = &self.pairs[country][target].standoff;
        war::explain_threat_in(&self.state, &self.defs, country, standoff, out)
    }

    pub fn explain_submission(
        &self,
        country: CountryId,
        target: CountryId,
        demands: &Demands,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let standoff = &self.pairs[country][target].standoff;
        war::explain_submission_in(&self.state, &self.defs, standoff, demands, out)
    }

    pub fn demandable(&self, country: CountryId, target: CountryId) -> Vec<Demand> {
        let from = war::payers(&self.state, [country, target]);
        let nodes = from.iter().flat_map(|payer| &self.nodes[*payer]);
        let mut nodes: Vec<NodeId> = nodes.copied().collect();
        nodes.sort_unstable();
        let is_port = |node| self.ports[node];
        war::demands_on(
            &self.state,
            &self.defs,
            country,
            &from,
            nodes.into_iter(),
            is_port,
        )
    }

    pub fn explain_demand_cost(
        &self,
        country: CountryId,
        target: CountryId,
        demand: Demand,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let Pair {
            standoff, people, ..
        } = &self.pairs[country][target];
        let share = |node: NodeId| {
            let local = self.roster.pops[node].iter().copied();
            war::share_at(&self.state, node, local, &standoff.sides[1], *people)
        };
        war::explain_cost(&self.defs, demand, share, out)
    }
}
