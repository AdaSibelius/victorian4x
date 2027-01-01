//! What a state owns and owes, and who that came from.

use defs::{Cause, CountryId, Defs, Posting, Term};

use super::explain_tariff_revenue;
use crate::explain::Sum;
use crate::state::{Source, State};

const DAYS_PER_WEEK: u64 = 7;

pub(crate) fn explain_treasury(
    state: &State,
    country: CountryId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let mut sum = Sum::new(out);
    sum.add(
        Cause::OpeningBalance,
        state.countries.ledger[country].opening,
    );
    add_postings(&mut sum, state, country);
    sum.total()
}

/// The change of the treasury since the last weekly settlement began.
pub(crate) fn explain_week_net(
    state: &State,
    country: CountryId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let mut sum = Sum::new(out);
    add_postings(&mut sum, state, country);
    sum.total()
}

fn add_postings(sum: &mut Sum, state: &State, country: CountryId) {
    let ledger = &state.countries.ledger[country];
    for posting in Posting::ALL {
        sum.add(posting.cause(), ledger.posted[posting as usize]);
    }
}

/// One line of the treasury's ledger, by whom the money came from or went to.
pub(crate) fn explain_posting(
    state: &State,
    country: CountryId,
    posting: Posting,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    if posting == Posting::Tariffs {
        return explain_tariff_revenue(state, country, out);
    }
    let ledger = &state.countries.ledger[country];
    let mut sum = Sum::new(out);
    let [first, last] = Source::ENDS;
    for ((_, source), pounds) in ledger.sources.range((posting, first)..=(posting, last)) {
        sum.add(source.cause(posting), *pounds);
    }
    sum.add_rest(ledger.posted[posting as usize]);
    sum.total()
}

/// What a state earned and spent in the week that ends now moves its averages. Before the ledgers
/// are opened again. The first week does not count: it ends with the first settlement, so nobody has
/// paid or earned anything yet.
pub(super) fn average(state: &mut State, defs: &Defs) {
    if state.days_elapsed <= DAYS_PER_WEEK {
        return;
    }
    let countries = &mut state.countries;
    for country in defs.scenario.countries.ids() {
        let week = countries.ledger[country].averages();
        let averages = &mut countries.averages[country];
        let share = 1.0 / defs.budget.reserve.average_weeks;
        averages.revenue += share * (week.revenue - averages.revenue);
        averages.regular_spending += share * (week.regular_spending - averages.regular_spending);
    }
}
