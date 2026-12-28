//! Derivations of what a state owns, owes, earns, spends, and charges.

use defs::{CountryId, GoodId, Posting, Term};

use super::as_set;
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

    /// Pounds a country owes.
    pub fn explain_debt(&self, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_debt(&self.state, country, out)
    }

    /// Pounds of debt at which a country stops hiring and buying. A rule of the game.
    pub fn explain_credit_limit(&self, out: Option<&mut Vec<Term>>) -> f64 {
        as_set(self.defs.economy.state.credit_limit, out)
    }

    /// Pounds a country can still borrow.
    pub fn explain_credit_left(&self, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
        economy::explain_credit_left(&self.state, &self.defs, country, out)
    }

    /// Share of all income that the state takes. A decision, so there is nothing to derive.
    pub fn explain_income_tax(&self, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
        as_set(self.state.countries.income_tax[country], out)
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
