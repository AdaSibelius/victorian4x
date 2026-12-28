//! What a state owns and owes, and who that came from.

use defs::{Cause, CountryId, Defs, FormationId, PopId, Posting, Term};

use super::explain_tariff_revenue;
use crate::explain::Sum;
use crate::state::{Source, State};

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
    let first = Source::Pop(PopId(0));
    let last = Source::Formation(FormationId(u32::MAX));
    for ((_, source), pounds) in ledger.sources.range((posting, first)..=(posting, last)) {
        sum.add(source.cause(), *pounds);
    }
    sum.add_rest(ledger.posted[posting as usize]);
    sum.total()
}

/// Pounds a state owes: a treasury below zero.
pub(crate) fn explain_debt(state: &State, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
    let mut treasury = Vec::new();
    let balance = explain_treasury(state, country, Some(&mut treasury));
    let mut sum = Sum::new(out);
    if balance < 0.0 {
        for term in treasury {
            sum.add(term.cause, -term.amount);
        }
    }
    sum.total()
}

/// Pounds a state can still borrow. Startup capital may take it below zero (ADR-019).
pub(crate) fn explain_credit_left(
    state: &State,
    defs: &Defs,
    country: CountryId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let mut sum = Sum::new(out);
    sum.add(Cause::CreditLimit, defs.economy.state.credit_limit);
    sum.add(Cause::Debt, -explain_debt(state, country, None));
    sum.total()
}
