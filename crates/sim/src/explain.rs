//! Displayed numbers and their derivations (ADR-005). The tick computes its values with the
//! same functions, so a derivation cannot disagree with the rule it explains.

use defs::{BuildingId, Cause, CountryId, GoodId, LinkId, NodeId, PopId, Term};

use crate::state::Posting;
use crate::{economy, World};

/// Terms of a derivation, written down only when someone asks for them.
pub(crate) struct Sum<'a> {
    total: f64,
    out: Option<&'a mut Vec<Term>>,
}

impl<'a> Sum<'a> {
    pub(crate) fn new(out: Option<&'a mut Vec<Term>>) -> Self {
        Self { total: 0.0, out }
    }

    pub(crate) fn add(&mut self, cause: Cause, amount: f64) {
        self.write(cause, None, amount);
    }

    /// Multiply everything added so far.
    pub(crate) fn scale(&mut self, cause: Cause, factor: f64) {
        self.write(cause, Some(factor), self.total * factor - self.total);
    }

    pub(crate) fn total(&self) -> f64 {
        self.total
    }

    fn write(&mut self, cause: Cause, factor: Option<f64>, amount: f64) {
        self.total += amount;
        if let Some(terms) = &mut self.out {
            terms.push(Term {
                cause,
                factor,
                amount,
            });
        }
    }
}

/// Each function returns the value and, if asked, appends the terms that sum to it. IDs must
/// come from this world.
impl World {
    /// Units of `good` a building made in its last weekly production.
    pub fn explain_output(
        &self,
        building: BuildingId,
        good: GoodId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        match &self.state.buildings.last_run[building] {
            Some(run) => economy::explain_output(&self.defs, run, good, out),
            None => 0.0,
        }
    }

    /// Pounds per unit of `good` at a node.
    pub fn explain_price(&self, node: NodeId, good: GoodId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_price(&self.defs, &self.state.nodes.market[node], good, out)
    }

    /// Pounds a worker of this pop earns per week, before tax.
    pub fn explain_wage(&self, pop: PopId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_wage(&self.defs, &self.state.pops, pop, out)
    }

    /// From 0 (nothing to live on) to 20 (as many luxuries as a pop buys).
    pub fn explain_standard_of_living(&self, pop: PopId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_standard_of_living(&self.defs, &self.state.pops, pop, out)
    }

    /// Pounds in a country's treasury, from the balance when the last weekly settlement began.
    pub fn explain_treasury(&self, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
        let ledger = &self.state.countries.ledger[country];
        let mut sum = Sum::new(out);
        sum.add(Cause::OpeningBalance, ledger.opening);
        for posting in Posting::ALL {
            sum.add(posting.cause(), ledger.posted[posting as usize]);
        }
        sum.total()
    }

    /// Pounds of tariffs a country received in the last weekly settlement, by good and country
    /// of origin.
    pub fn explain_tariff_revenue(&self, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_tariff_revenue(&self.state, country, out)
    }

    /// Units of `good` that arrived at a node in the last seven days, less those sent away.
    pub fn explain_net_flow(&self, node: NodeId, good: GoodId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_net_flow(&self.state, node, good, out)
    }

    /// Tons a link can take in any seven days.
    pub fn explain_link_capacity(&self, link: LinkId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_link_capacity(&self.defs, &self.state, link, out)
    }

    /// Share of a link's capacity that the cargo of the last seven days used, by good.
    pub fn explain_link_load(&self, link: LinkId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_link_load(&self.defs, &self.state, link, out)
    }

    /// Pounds to bring one ton over a link at its present load.
    pub fn explain_freight_cost(&self, link: LinkId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_link_cost(&self.defs, &self.state, link, out)
    }

    /// The part of the freight cost that a load above 90% adds.
    pub fn explain_congestion_surcharge(&self, link: LinkId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_congestion_surcharge(&self.defs, &self.state, link, out)
    }

    /// Days from one end of a link to the other.
    pub fn transit_days(&self, link: LinkId) -> u32 {
        economy::transit_days(&self.defs, link)
    }
}
