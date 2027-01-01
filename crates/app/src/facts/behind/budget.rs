//! The same for what a state takes, spends, and owes.

use defs::{Cause, CountryId, Measure, NodeId, PopId, Posting, Rate};

use crate::facts::Facts;

impl Facts<'_> {
    /// Both excises are one term, so it leads to the one that took more of it.
    pub(super) fn main_excise(self, pop: PopId, country: CountryId) -> Rate {
        let figure = self.figure(Measure::Wealth(pop));
        let paid = |purchases: Cause, rate: Rate| {
            let terms = figure.iter().flat_map(|figure| figure.terms.iter());
            let spent = terms.filter(|term| term.cause == purchases);
            let spent: f64 = spent.map(|term| term.amount.abs()).sum();
            spent * self.value(Measure::Rate(country, rate)).unwrap_or(0.0)
        };
        let needs = paid(Cause::BasicPurchases, Rate::Necessities);
        let comforts = paid(Cause::LuxuryPurchases, Rate::Comforts);
        if needs > comforts {
            Rate::Necessities
        } else {
            Rate::Comforts
        }
    }

    pub(super) fn budget_measure_behind(self, measure: Measure, cause: Cause) -> Option<Measure> {
        let owner = |node: NodeId| self.snapshot.owners[node];
        Some(match (measure, cause) {
            (Measure::Debt(country) | Measure::DebtYears(country), Cause::LentBy(lender)) => {
                Measure::Bonds { country, lender }
            }
            (Measure::WeekPosted(country, Posting::Interest), Cause::LentBy(lender)) => {
                Measure::BondCost { country, lender }
            }
            (Measure::WeekPosted(country, _), Cause::BankLoans) => Measure::Notes(country),
            (Measure::BondCost { country, lender }, Cause::Debt) => {
                Measure::Bonds { country, lender }
            }
            (Measure::BondCost { country, lender }, Cause::Interest) => {
                Measure::BondInterest { country, lender }
            }
            (Measure::InterestAsked(country), Cause::Debt) => Measure::DebtYears(country),
            (Measure::Approval(country, _), Cause::Bankruptcy) => Measure::Debt(country),
            (Measure::Money(country), Cause::Treasury) => Measure::Treasury(country),
            (Measure::Price(node, _), Cause::PriceLevel) => Measure::PricesPaid(owner(node)?),
            (Measure::Wage(pop), Cause::PriceLevel) => {
                Measure::PricesPaid(owner(self.snapshot.pops[pop].node)?)
            }
            (Measure::FreightCost(_), Cause::DuesAt(node)) => {
                Measure::Rate(owner(node)?, Rate::PortDues)
            }
            _ => return None,
        })
    }
}
