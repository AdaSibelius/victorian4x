//! Derivations of what a government is thought of, what it can handle, and how far its research
//! and colonies are.

use defs::{ComponentId, CountryId, GoodId, IgId, NodeId, PopId, TechBranch, TechId, Term};

use crate::{economy, government, World};

impl World {
    /// Share of a country's clout that an interest group had at the last monthly count.
    pub fn explain_clout(
        &self,
        country: CountryId,
        group: IgId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        government::explain_clout(&self.state, country, group, out)
    }

    /// Points of approval a government had from an interest group at the last monthly count. 0 is
    /// indifference.
    pub fn explain_approval(
        &self,
        country: CountryId,
        group: IgId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        government::explain_approval(&self.state, country, group, out)
    }

    /// Share of a country's clout that is turned against its government.
    pub fn explain_unrest(&self, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
        government::explain_unrest(&self.state, &self.defs, country, out)
    }

    /// How many times over a pop's wage buys all its needs at local prices.
    pub fn explain_real_wage(&self, pop: PopId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_real_wage(&self.state, &self.defs, pop, out)
    }

    /// The real wage of the average follower of an interest group.
    pub fn explain_group_real_wage(
        &self,
        country: CountryId,
        group: IgId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let citizens = self.state.citizens(country);
        government::explain_group_real_wage(&self.state, &self.defs, citizens, group, out)
    }

    /// The standard of living of the average follower of an interest group.
    pub fn explain_group_living(
        &self,
        country: CountryId,
        group: IgId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let citizens = self.state.citizens(country);
        government::explain_group_living(&self.state, &self.defs, citizens, group, out)
    }

    /// The mean of a country's tariffs on a good, by where it comes from.
    pub fn explain_average_tariff(
        &self,
        country: CountryId,
        good: GoodId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let rate = |partner| self.explain_tariff_rate(country, partner, good, None);
        government::explain_average_tariff(&self.state, country, good, rate, out)
    }

    /// Research points a country earns a week.
    pub fn explain_research_points(&self, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
        government::explain_research_points(&self.state, &self.defs, country, out)
    }

    /// Research points a week for one branch.
    pub fn explain_branch_points(
        &self,
        country: CountryId,
        branch: TechBranch,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        government::explain_branch_points(&self.state, &self.defs, country, branch, out)
    }

    /// Share of a tech's cost that a country has paid.
    pub fn explain_tech_progress(
        &self,
        country: CountryId,
        tech: TechId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        government::explain_tech_progress(&self.state, &self.defs, country, tech, out)
    }

    /// Whether a country knows how to make a ship or army component.
    pub fn component_unlocked(&self, country: CountryId, component: ComponentId) -> bool {
        let needed = self.defs.components[component].unlocked_by;
        needed.is_none_or(|tech| self.state.countries.techs[country].contains(&tech))
    }

    /// Bureaucracy a country has to spare.
    pub fn explain_bureaucracy(&self, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
        government::explain_bureaucracy(&self.state, &self.defs, country, out)
    }

    /// Share of the colony at a frontier that is established. 0 without a colony.
    pub fn explain_colony_progress(&self, node: NodeId, out: Option<&mut Vec<Term>>) -> f64 {
        self.state.nodes.colony[node]
            .as_ref()
            .map_or(0.0, |colony| {
                government::explain_colony_progress(&self.defs, colony, out)
            })
    }

    /// What the last month added to the colony at a frontier. 0 before its first full count.
    pub fn explain_colony_growth(&self, node: NodeId, out: Option<&mut Vec<Term>>) -> f64 {
        let colony = self.state.nodes.colony[node].as_ref();
        let month = colony.and_then(|colony| colony.last_month.as_ref());
        month.map_or(0.0, |month| {
            government::explain_colony_growth(&self.defs, month, out)
        })
    }
}
