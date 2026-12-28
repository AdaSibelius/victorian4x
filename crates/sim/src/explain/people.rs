//! Derivations of how people live, one pop or a whole country.

use defs::{CountryId, IgId, PopId, Term};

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

    /// Share of a pop's workforce that no building hired last week.
    pub fn explain_unemployment(&self, pop: PopId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_unemployment(&self.state, &self.defs, pop, out)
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

    /// Share of a country's workforce that found no job last week.
    pub fn explain_national_unemployment(
        &self,
        country: CountryId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        economy::explain_national_unemployment(&self.state, &self.defs, country, out)
    }
}
