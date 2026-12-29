//! Derivations of how people live, one pop or a whole country.

use defs::{CountryId, IgId, Livelihood, NodeId, PopId, Term};

use crate::{economy, World};

impl World {
    /// People in a pop.
    pub fn explain_pop_size(&self, pop: PopId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_pop_size(&self.state, pop, out)
    }

    /// Pounds a pop has saved.
    pub fn explain_wealth(&self, pop: PopId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_wealth(&self.state, pop, out)
    }

    /// Pounds a worker of this pop earns per week, before tax.
    pub fn explain_wage(&self, pop: PopId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_wage(&self.defs, &self.state.pops, pop, out)
    }

    /// From 0 (nothing to live on) to 20 (as many luxuries as a pop buys).
    pub fn explain_standard_of_living(&self, pop: PopId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_standard_of_living(&self.defs, &self.state.pops, pop, out)
    }

    /// Population-weighted standard of living at a single node.
    pub fn explain_node_standard_of_living(
        &self,
        node: NodeId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let pops: Vec<_> = self.state.pops_at(node).collect();
        economy::explain_node_standard_of_living(&self.state, &self.defs, &pops, out)
    }

    /// Share of a pop's workforce that had nothing to live on last week.
    pub fn explain_unemployment(&self, pop: PopId, out: Option<&mut Vec<Term>>) -> f64 {
        let node = self.state.pops.node[pop];
        let (local, neighbors) = (self.state.buildings_at(node), self.state.pops_at(node));
        economy::explain_unemployment(&self.state, &self.defs, pop, local, neighbors, out)
    }

    /// Pounds that enslaved people would have been paid for last week's work, less their keep.
    pub fn explain_unpaid_work(&self, pop: PopId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_unpaid_work(&self.state, pop, out)
    }

    /// Share of a pop that leans to an interest group.
    pub fn explain_support(&self, pop: PopId, group: IgId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_support(&self.state, &self.defs, pop, group, out)
    }

    /// People in a country.
    pub fn explain_population(&self, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_population(&self.state, country, out)
    }

    /// The standard of living of the average person in a country.
    pub fn explain_average_standard_of_living(
        &self,
        country: CountryId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        economy::explain_average_standard_of_living(&self.state, &self.defs, country, out)
    }

    /// Share of a country's workforce that had nothing to live on last week.
    pub fn explain_national_unemployment(
        &self,
        country: CountryId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let citizens: Vec<_> = self.state.citizens(country).collect();
        let unemployment = |pop| self.explain_unemployment(pop, None);
        economy::explain_national_unemployment(
            &self.state,
            &self.defs,
            &citizens,
            unemployment,
            out,
        )
    }

    /// Share of a country's workforce with one kind of living last week.
    pub fn explain_living(
        &self,
        country: CountryId,
        living: Livelihood,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let citizens: Vec<_> = self.state.citizens(country).collect();
        economy::explain_living(&self.state, &self.defs, &citizens, living, out)
    }

    /// Mean price distance from base across all markets owned by a country.
    pub fn explain_price_index(&self, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_price_index(&self.state, &self.defs, country, out)
    }

    /// Capacity-weighted load across links touching a country's nodes.
    pub fn explain_national_freight_load(
        &self,
        country: CountryId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        economy::explain_national_freight_load(&self.defs, &self.state, country, out)
    }
}
