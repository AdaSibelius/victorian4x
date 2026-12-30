//! Derivations of what a company has, earns, and pays.

use defs::{Cause, CompanyId, Corporate, Defs, Term};

use super::runs;
use crate::explain::Sum;
use crate::state::State;

/// Pounds that a company has at hand, from what it had when the last weekly settlement began.
pub(crate) fn explain_cash(state: &State, company: CompanyId, out: Option<&mut Vec<Term>>) -> f64 {
    let accounts = &state.companies.accounts[company];
    let mut sum = Sum::new(out);
    sum.add(Cause::OpeningBalance, accounts.opening);
    let entries = [
        (Cause::Corporate(Corporate::PassedOn), accounts.passed_on),
        (Cause::Corporate(Corporate::Fares), accounts.fares),
        (Cause::Corporate(Corporate::Surcharges), accounts.surcharges),
        (Cause::Corporate(Corporate::UpkeepGoods), accounts.supplies),
        (Cause::Corporate(Corporate::ProfitTax), accounts.profit_tax),
        (Cause::Corporate(Corporate::Rescues), accounts.rescues),
        (
            Cause::Corporate(Corporate::SharesSold),
            accounts.shares_sold,
        ),
        (
            Cause::Corporate(Corporate::DividendsPaid),
            accounts.dividends,
        ),
        (Cause::Corporate(Corporate::Expansion), accounts.expansion),
        (Cause::Corporate(Corporate::Takeovers), accounts.takeovers),
        (
            Cause::Corporate(Corporate::CharterFees),
            accounts.charter_fees,
        ),
    ];
    for (cause, pounds) in entries {
        if pounds != 0.0 {
            sum.add(cause, pounds);
        }
    }
    sum.total()
}

/// Pounds that its businesses passed on and its links earned last week, before tax.
pub(crate) fn explain_profit(
    state: &State,
    company: CompanyId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let accounts = &state.companies.accounts[company];
    let mut sum = Sum::new(out);
    if state.companies.industry[company].is_none() {
        sum.add(Cause::Corporate(Corporate::Fares), accounts.fares);
        sum.add(Cause::Corporate(Corporate::Surcharges), accounts.surcharges);
        sum.add(Cause::Corporate(Corporate::UpkeepGoods), accounts.supplies);
        return sum.total();
    }
    for (building, site) in &state.companies.sites {
        if site.company == company && site.passed_on > 0.0 {
            sum.add(Cause::Building(*building), site.passed_on);
        }
    }
    sum.total()
}

/// Pounds of tax on that.
pub(crate) fn explain_profit_tax(
    state: &State,
    company: CompanyId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let mut sum = Sum::new(out);
    if state.companies.industry[company].is_none() {
        sum.add(
            Cause::Corporate(Corporate::ProfitTax),
            -state.companies.accounts[company].profit_tax,
        );
        return sum.total();
    }
    for (building, site) in &state.companies.sites {
        if site.company == company && site.profit_tax > 0.0 {
            sum.add(Cause::Building(*building), site.profit_tax);
        }
    }
    sum.total()
}

/// Places of business, or the links that a carrier runs at one end or both.
pub(crate) fn explain_sites(
    state: &State,
    defs: &Defs,
    company: CompanyId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let mut sum = Sum::new(out);
    if state.companies.industry[company].is_none() {
        let links = defs.scenario.links.ids();
        for link in links.filter(|link| runs(state, defs, *link).contains(&Some(company))) {
            sum.add(Cause::Link(link), 1.0);
        }
        return sum.total();
    }
    for building in state.companies.sites_of(company) {
        sum.add(Cause::Building(building), 1.0);
    }
    sum.total()
}
