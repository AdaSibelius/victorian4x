//! Derivations of what a state owns, owes, earns, spends, and charges.

use defs::{Cause, CountryId, GoodId, Posting, Rate, Term};

use super::{as_set, Sum};
use crate::state::Loan;
use crate::{diplomacy, economy, World};

impl World {
    /// Pounds in a country's treasury, from the balance when the last weekly settlement began.
    pub fn explain_treasury(&self, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_treasury(&self.state, country, out)
    }

    /// Pounds the treasury gained or lost since the last weekly settlement began.
    pub fn explain_week_net(&self, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_week_net(&self.state, country, out)
    }

    /// One kind of income or spending since the last weekly settlement began, by whom it came from
    /// or went to.
    pub fn explain_posting(
        &self,
        country: CountryId,
        posting: Posting,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        economy::explain_posting(&self.state, country, posting, out)
    }

    /// Pounds of tariffs a country received in the last weekly settlement, by good and country
    /// of origin.
    pub fn explain_tariff_revenue(&self, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_tariff_revenue(&self.state, country, out)
    }

    /// Pounds a country owes, by where its lenders live.
    pub fn explain_debt(&self, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_debt(&self.state, country, out)
    }

    /// The same in years of revenue.
    pub fn explain_debt_years(&self, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_debt_years(&self.state, country, out)
    }

    /// Pounds a country wants to have at hand.
    pub fn explain_reserve(&self, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_reserve(&self.state, &self.defs, country, out)
    }

    /// Interest that a country would pay on new bonds, as a share of a year.
    pub fn explain_interest_asked(&self, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_interest_asked(&self.state, &self.defs, country, out)
    }

    /// Pounds of bonds of a country in the hands of people in `lender`.
    pub fn explain_bonds(
        &self,
        country: CountryId,
        lender: CountryId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        as_set(self.loan(country, lender).owed, out)
    }

    /// The interest agreed for them, as a share of a year.
    pub fn explain_bond_interest(
        &self,
        country: CountryId,
        lender: CountryId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        as_set(self.loan(country, lender).interest, out)
    }

    /// The interest on them, in pounds a year.
    pub fn explain_bond_cost(
        &self,
        country: CountryId,
        lender: CountryId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let loan = self.loan(country, lender);
        let mut sum = Sum::new(out);
        sum.add(Cause::Debt, loan.owed);
        sum.scale(Cause::Interest, loan.interest);
        sum.total()
    }

    fn loan(&self, country: CountryId, lender: CountryId) -> Loan {
        let loans = &self.state.countries.debt[country].loans;
        loans.get(&lender).copied().unwrap_or_default()
    }

    /// A tax or another number that a government decided on, so there is nothing to derive.
    pub fn explain_rate(&self, country: CountryId, rate: Rate, out: Option<&mut Vec<Term>>) -> f64 {
        as_set(self.state.countries.rates[country][rate], out)
    }

    /// Pounds in the hands of everyone and everything in a country.
    pub fn explain_money(&self, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_money(&self.state, country, out)
    }

    /// Pounds of notes that the bank of a country has lent.
    pub fn explain_notes(&self, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_notes(&self.state, country, out)
    }

    /// The same as a share of all money in the country.
    pub fn explain_notes_share(&self, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_notes_share(&self.state, country, out)
    }

    /// What was paid at the last markets of a country, as a share of base prices.
    pub fn explain_prices_paid(&self, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_prices_paid(&self.state, &self.defs, country, out)
    }

    /// What the bank of a country wants that to be.
    pub fn explain_prices_wanted(&self, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
        as_set(self.state.countries.bank[country].prices_wanted, out)
    }

    /// Share of the price charged on a good that `importer` buys from `partner`: what the country
    /// decided, less what a trade pact takes off.
    pub fn explain_tariff_rate(
        &self,
        importer: CountryId,
        partner: CountryId,
        good: GoodId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let countries = [importer, partner];
        diplomacy::explain_tariff_rate(&self.state, &self.defs, countries, good, out)
    }
}
