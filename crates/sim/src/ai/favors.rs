//! What a country that nobody plays does for companies, and what it sells them.

use defs::{CompanyId, CountryId, Defs, Rate, RateSteps, WorldCommand};

use super::{budget, companies::open_companies, order};
use crate::command;
use crate::economy::{companies, explain_debt_years, explain_reserve, DAYS_PER_YEAR};
use crate::state::State;

/// Whether a treasury holds at least so many times its reserve.
fn holds(state: &State, defs: &Defs, country: CountryId, times: f64) -> bool {
    state.countries.treasury[country] >= times * explain_reserve(state, defs, country, None)
}

/// Once a month, a state with a full treasury and little debt pays a step more of what companies
/// build, and one that is short of money or deep in debt a step less.
pub(super) fn set_subsidy(state: &mut State, defs: &Defs, country: CountryId) {
    let rules = &defs.ai.companies.subsidy;
    let holds = |times| holds(state, defs, country, times);
    let owed = explain_debt_years(state, country, None);
    let raise = holds(rules.raise_at_reserve) && owed <= rules.raise_at_debt;
    let cut = !holds(rules.cut_at_reserve) || owed > rules.cut_at_debt;
    if !raise && !cut {
        return;
    }
    let steps = RateSteps {
        rate: Rate::Subsidy,
        least: 0.0,
        most: rules.most,
        step: rules.step,
    };
    if let Some(share) = budget::next(state, defs, country, &steps, raise) {
        state.countries.rates[country].subsidy = share;
    }
}

/// A treasury short of its reserve sells a charter to the company that pays the most for one, among
/// those without a rival in their industry. Then it waits.
pub(super) fn sell_charter(state: &mut State, defs: &Defs, country: CountryId) {
    let rules = &defs.ai.companies.charters;
    if holds(state, defs, country, rules.sell_at_reserve) {
        return;
    }
    let wait = u64::from(rules.years_between) * DAYS_PER_YEAR;
    let last = companies::last_granted(state, defs, country);
    if last.is_some_and(|day| state.days_elapsed < day + wait) {
        return;
    }
    let open = open_companies(state, country);
    let industry = |company: &CompanyId| state.companies.industry[*company];
    let alone = open.iter().filter(|company| {
        let same = open
            .iter()
            .filter(|other| industry(other) == industry(company));
        same.count() == 1
    });
    let grant = |company| WorldCommand::GrantCharter { country, company };
    let offers = alone.filter_map(|company| {
        let fee = companies::explain_charter_fee(state, defs, *company, None);
        let pays = fee > 0.0 && command::check(state, defs, grant(*company)).is_ok();
        pays.then_some((*company, fee))
    });
    let best = offers.max_by(|(a, fee_a), (b, fee_b)| fee_a.total_cmp(fee_b).then(b.cmp(a)));
    if let Some((company, _)) = best {
        order(state, defs, grant(company));
    }
}
