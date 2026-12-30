//! Displayed numbers and their derivations (ADR-005). The tick computes its values with the
//! same functions, so a derivation cannot disagree with the rule it explains.
//!
//! Each `World::explain_*` returns the value and, if asked, appends the terms that sum to it. IDs
//! must come from that world.

mod companies;
mod crises;
mod diplomacy;
mod forces;
mod government;
mod people;
mod places;
mod treasury;
mod war;

use defs::{Cause, Term};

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

    /// Account for a value that an older version of the game did not explain. Differences from
    /// rounding are no such thing.
    pub(crate) fn add_rest(&mut self, value: f64) {
        let rest = value - self.total;
        if rest.abs() > 1e-6 {
            self.add(Cause::Unrecorded, rest);
        }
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

/// A number that is a fact or a decision instead of a result.
pub(crate) fn as_set(value: f64, out: Option<&mut Vec<Term>>) -> f64 {
    let mut sum = Sum::new(out);
    sum.add(Cause::AsSet, value);
    sum.total()
}
