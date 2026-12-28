//! Displayed numbers and their derivations (ADR-005). The tick computes its values with the
//! same functions, so a derivation cannot disagree with the rule it explains.

use defs::{BuildingId, Cause, CountryId, GoodId, NodeId, PopId, Term};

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
}
