//! Derivations of what companies have, earn, and rule.

use defs::{CompanyId, GoodId, IdVec, LinkId, Term};

use super::as_set;
use crate::economy::companies;
use crate::World;

impl World {
    /// Places of business of a company, or the links that a carrier runs.
    pub fn explain_sites(&self, company: CompanyId, out: Option<&mut Vec<Term>>) -> f64 {
        companies::explain_sites(&self.state, &self.defs, company, out)
    }

    /// Pounds that a company has at hand, from what it had when the last weekly settlement began.
    pub fn explain_company_cash(&self, company: CompanyId, out: Option<&mut Vec<Term>>) -> f64 {
        companies::explain_cash(&self.state, company, out)
    }

    /// Pounds that its businesses passed on, or its links earned, in the last week before tax.
    pub fn explain_company_profit(&self, company: CompanyId, out: Option<&mut Vec<Term>>) -> f64 {
        companies::explain_profit(&self.state, company, out)
    }

    /// Pounds of tax on that.
    pub fn explain_company_tax(&self, company: CompanyId, out: Option<&mut Vec<Term>>) -> f64 {
        companies::explain_profit_tax(&self.state, company, out)
    }

    /// Pounds that a company and its businesses have, in money and equipment.
    pub fn explain_company_worth(&self, company: CompanyId, out: Option<&mut Vec<Term>>) -> f64 {
        companies::explain_worth(&self.state, company, out)
    }

    /// Share of all units of a good offered at the last markets of its country that came from a
    /// company.
    pub fn explain_market_share(
        &self,
        company: CompanyId,
        good: GoodId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let holdings = companies::Holdings::new(&self.state, &self.defs);
        holdings.explain_share(&self.state, company, good, out)
    }

    /// The good of which each company offered the largest share in its country, if it offered any.
    pub fn main_goods(&self) -> IdVec<CompanyId, Option<GoodId>> {
        let holdings = companies::Holdings::new(&self.state, &self.defs);
        let main_good = |company| {
            let share = |good| holdings.explain_share(&self.state, company, good, None);
            let goods = holdings.goods(company);
            goods.max_by(|a, b| share(*a).total_cmp(&share(*b)).then(b.cmp(a)))
        };
        self.state.companies.home.ids().map(main_good).collect()
    }

    /// Share of its output of a good that a company holds back to keep it dear.
    pub fn explain_held_back(
        &self,
        company: CompanyId,
        good: GoodId,
        out: Option<&mut Vec<Term>>,
    ) -> f64 {
        let holdings = companies::Holdings::new(&self.state, &self.defs);
        holdings.explain_held_back(&self.state, &self.defs, company, good, out)
    }

    /// Pounds that a company would pay for a charter today.
    pub fn explain_charter_fee(&self, company: CompanyId, out: Option<&mut Vec<Term>>) -> f64 {
        companies::explain_charter_fee(&self.state, &self.defs, company, out)
    }

    /// Days until the charter of a company runs out. 0 without one.
    pub fn explain_charter_days(&self, company: CompanyId, out: Option<&mut Vec<Term>>) -> f64 {
        as_set(self.charter_days(company) as f64, out)
    }

    fn charter_days(&self, company: CompanyId) -> u64 {
        let state = &self.state;
        let industry = state.companies.industry[company];
        let place = state.country_of(company).zip(industry);
        let charter = place.and_then(|(of, industry)| companies::in_force(state, of, industry));
        let charter = charter.filter(|charter| charter.company == company);
        charter.map_or(0, |charter| charter.until - state.days_elapsed)
    }

    /// Pounds that carriers earned on a link in the last week.
    pub fn explain_link_earnings(&self, link: LinkId, out: Option<&mut Vec<Term>>) -> f64 {
        companies::explain_link_earnings(&self.state, link, out)
    }

    /// Share of the capacity of a link that its state of repair leaves.
    pub fn explain_link_condition(&self, link: LinkId, out: Option<&mut Vec<Term>>) -> f64 {
        companies::explain_link_condition(&self.state, &self.defs, link, out)
    }

    /// Who runs each end of a link. `None` stands for local people.
    pub fn carriers(&self, link: LinkId) -> [Option<CompanyId>; 2] {
        companies::runs(&self.state, &self.defs, link)
    }
}
