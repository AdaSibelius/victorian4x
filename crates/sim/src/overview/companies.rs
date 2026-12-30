//! What companies have of the markets of their countries.

use defs::{CompanyId, GoodId, Term};

use super::Overview;

impl Overview<'_> {
    /// What a company offered at the last markets of its country.
    pub fn goods_offered(&self, company: CompanyId) -> impl Iterator<Item = GoodId> + '_ {
        self.holdings.goods(company)
    }

    pub fn explain_market_share(
        &self,
        company: CompanyId,
        good: GoodId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        self.holdings.explain_share(&self.state, company, good, out)
    }

    pub fn explain_held_back(
        &self,
        company: CompanyId,
        good: GoodId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let (state, defs) = (&self.state, &self.defs);
        self.holdings
            .explain_held_back(state, defs, company, good, out)
    }
}
