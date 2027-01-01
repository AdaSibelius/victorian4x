//! The sole right to open new places of an industry in a country.

use defs::{
    BuildingTypeId, Cause, CompanyId, Corporate, CountryId, Defs, IndustryId, Posting, Term,
};

use super::super::bonds::DAYS_PER_YEAR;
use super::projects::raise;
use super::shares::explain_worth;
use crate::explain::Sum;
use crate::state::{Charter, Source, State};

/// The company that alone may open new places in the industry of a building type today.
pub(crate) fn chartered(
    state: &State,
    defs: &Defs,
    country: CountryId,
    building_type: BuildingTypeId,
) -> Option<CompanyId> {
    let industry = defs.companies.industry_of(building_type)?;
    in_force(state, country, industry).map(|charter| charter.company)
}

pub(crate) fn in_force(
    state: &State,
    country: CountryId,
    industry: IndustryId,
) -> Option<&Charter> {
    let charter = state.companies.charters.get(&(country, industry))?;
    let holds = charter.until > state.days_elapsed && state.companies.is_open(charter.company);
    holds.then_some(charter)
}

/// `days_elapsed` of the day on which a country granted its latest charter.
pub(crate) fn last_granted(state: &State, defs: &Defs, country: CountryId) -> Option<u64> {
    let charters = state.companies.charters.iter();
    let ours = charters.filter(|((of, _), _)| *of == country);
    ours.map(|(_, charter)| charter.until - duration(defs))
        .max()
}

/// Days.
fn duration(defs: &Defs) -> u64 {
    u64::from(defs.companies.charters.years) * DAYS_PER_YEAR
}

/// The company pays from its cash, and by selling shares.
pub(crate) fn grant(state: &mut State, defs: &Defs, country: CountryId, company: CompanyId) {
    let industry = state.companies.industry[company];
    let industry = industry.expect("only companies with an industry get a charter");
    let fee = explain_fee(state, defs, company, None);
    raise(state, defs, company, fee - state.companies.cash[company]);
    let fee = fee.min(state.companies.cash[company]);
    state
        .companies
        .post(company, |accounts| &mut accounts.charter_fees, -fee);
    let source = Source::Company(company);
    let posting = Posting::CharterFees;
    state.countries.post(country, posting, source, fee);
    let until = state.days_elapsed + duration(defs);
    let charter = Charter { company, until };
    state
        .companies
        .charters
        .insert((country, industry), charter);
}

/// Pounds that a company pays for a charter.
pub(crate) fn explain_fee(
    state: &State,
    defs: &Defs,
    company: CompanyId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let mut sum = Sum::new(out);
    sum.add(
        Cause::Corporate(Corporate::Worth),
        explain_worth(state, company, None),
    );
    sum.scale(
        Cause::Corporate(Corporate::CharterFees),
        defs.companies.charters.fee_share,
    );
    sum.total()
}
