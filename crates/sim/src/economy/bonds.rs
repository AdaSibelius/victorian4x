//! Bonds: how states borrow from owners at home and abroad, what that costs, and what happens to a
//! state that does not pay (ADR-062).

use defs::{Cause, CountryId, Defs, Interrupt, PopId, Posting, Term};

use super::capital::{self, collect, hand_out, savings};
use super::finance::{receive, Income};
use crate::diplomacy;
use crate::explain::Sum;
use crate::state::{Loan, Source, State};

const WEEKS_PER_YEAR: f64 = 52.0;
const MONTHS_PER_YEAR: f64 = 12.0;
pub(crate) const DAYS_PER_YEAR: u64 = 365;
/// Pounds.
const TRACE: f64 = 1e-6;

/// Once a week, a state that runs short sells bonds to fill up its reserve, and one with much more
/// than that buys some back.
pub(super) fn balance(state: &mut State, defs: &Defs) {
    let rules = &defs.budget.reserve;
    for country in defs.scenario.countries.ids() {
        let reserve = explain_reserve(state, defs, country, None);
        let treasury = state.countries.treasury[country];
        if treasury < rules.borrow_below * reserve {
            borrow(state, defs, country, reserve - treasury);
        } else if treasury > rules.repay_above * reserve {
            repay(
                state,
                defs,
                country,
                (treasury - reserve) * rules.repay_share,
            );
        }
    }
}

/// Whether anyone would lend to a state today.
pub(crate) fn has_credit(state: &State, defs: &Defs, country: CountryId) -> bool {
    state.days_elapsed >= state.countries.debt[country].shut_until
        && explain_debt_years(state, country, None) < defs.budget.bonds.most_years
}

/// Sell bonds for `pounds`, or for as much as there is to lend. Owners at home are asked first, and
/// then those of every country that the state is not at war with.
pub(crate) fn borrow(state: &mut State, defs: &Defs, country: CountryId, pounds: f64) {
    if !has_credit(state, defs, country) {
        return;
    }
    let interest = explain_interest_asked(state, defs, country, None);
    let owners = capital::owners(state, defs);
    let peaceful = |other: &CountryId| state.diplomacy.war_between(country, *other).is_none();
    let abroad = owners.ids().filter(|other| *other != country);
    let abroad: Vec<CountryId> = abroad.filter(peaceful).collect();
    let mut wanted = pounds;
    for lender in std::iter::once(country).chain(abroad) {
        let lent = wanted.min(left_to_lend(state, defs, &owners[lender]));
        if lent <= 0.0 {
            continue;
        }
        wanted -= lent;
        collect(state, &owners[lender], lent, |savings| &mut savings.lent);
        let (posting, source) = (Posting::Borrowing, Source::Country(lender));
        state.countries.post(country, posting, source, lent);
        let loan = state.countries.debt[country].loans.entry(lender);
        let loan = loan.or_default();
        let owed = loan.owed + lent;
        loan.interest = (loan.interest * loan.owed + interest * lent) / owed;
        loan.owed = owed;
    }
}

/// Pounds that owners still lend this week, to whichever state asks for them.
fn left_to_lend(state: &State, defs: &Defs, owners: &[PopId]) -> f64 {
    let lent = owners.iter().map(|pop| -state.pops.savings[*pop].lent);
    let lent = lent.sum::<f64>().max(0.0);
    defs.budget.bonds.lending_share * (savings(state, owners) + lent) - lent
}

/// Buy back bonds for `pounds`, of all lenders alike, or for what the state owes or has if that is
/// less.
pub(crate) fn repay(state: &mut State, defs: &Defs, country: CountryId, pounds: f64) {
    let owed = state.countries.debt[country].owed();
    let treasury = state.countries.treasury[country].max(0.0);
    let mut paid = pounds.min(owed).min(treasury);
    if owed - paid < defs.budget.bonds.smallest {
        paid = owed.min(treasury);
    }
    if paid <= 0.0 {
        return;
    }
    let owners = capital::owners(state, defs);
    let loans = state.countries.debt[country].loans.clone();
    for (lender, loan) in loans {
        let part = loan.owed * paid / owed;
        pay_back(state, country, lender, &owners[lender], part);
    }
}

/// Pay back up to `pounds` to the people of one country alone.
pub(crate) fn repay_lender(
    state: &mut State,
    defs: &Defs,
    country: CountryId,
    lender: CountryId,
    pounds: f64,
) {
    let loan = state.countries.debt[country].loans.get(&lender);
    let owed = loan.map_or(0.0, |loan| loan.owed);
    let treasury = state.countries.treasury[country].max(0.0);
    let mut paid = pounds.min(owed).min(treasury);
    if owed - paid < defs.budget.bonds.smallest {
        paid = owed.min(treasury);
    }
    if paid > 0.0 {
        let owners = capital::owners(state, defs);
        pay_back(state, country, lender, &owners[lender], paid);
    }
}

/// Where nobody owns anything any more, nobody holds the bonds.
fn pay_back(
    state: &mut State,
    country: CountryId,
    lender: CountryId,
    owners: &[PopId],
    pounds: f64,
) {
    if capital::people(state, owners) <= 0.0 {
        return;
    }
    hand_out(state, owners, pounds, |savings| &mut savings.lent);
    let (posting, source) = (Posting::Repayment, Source::Country(lender));
    state.countries.post(country, posting, source, -pounds);
    let loans = &mut state.countries.debt[country].loans;
    let left = loans.get(&lender).map_or(0.0, |loan| loan.owed) - pounds;
    // Rounding may leave a trace of a debt that is paid off.
    if left > TRACE {
        loans.entry(lender).or_default().owed = left;
    } else {
        loans.remove(&lender);
    }
}

/// On the first of every month, each lender gets a twelfth of the year's interest, or the same part
/// of it as all others if the treasury does not hold enough. Interest is income, and taxed.
pub(super) fn pay_interest(state: &mut State, defs: &Defs) {
    let owners = capital::owners(state, defs);
    for country in defs.scenario.countries.ids() {
        let loans = state.countries.debt[country].loans.clone();
        let monthly = |loan: &Loan| loan.owed * loan.interest / MONTHS_PER_YEAR;
        let due: f64 = loans.values().map(monthly).sum();
        if due <= 0.0 {
            state.countries.debt[country].months_missed = 0;
            continue;
        }
        let funds = state.countries.treasury[country].max(0.0);
        let share = (funds / due).min(1.0);
        for (lender, loan) in &loans {
            let people = capital::people(state, &owners[*lender]);
            if people <= 0.0 {
                continue;
            }
            let paid = monthly(loan) * share;
            for pop in &owners[*lender] {
                let part = paid * state.pops.size[*pop] / people;
                receive(state, state.pops.node[*pop], *pop, part, Income::Interest);
            }
            let source = Source::Country(*lender);
            state
                .countries
                .post(country, Posting::Interest, source, -paid);
        }
        let debt = &mut state.countries.debt[country];
        debt.months_missed = if share < 1.0 {
            debt.months_missed + 1
        } else {
            0
        };
        if debt.months_missed >= defs.budget.bonds.patience_months {
            go_bankrupt(state, defs, country);
        }
    }
}

/// Part of the debt is written off, nobody lends for some years, and the countries of the lenders
/// remember it. Their approval at home follows from the date (see `government::politics`).
fn go_bankrupt(state: &mut State, defs: &Defs, country: CountryId) {
    let rules = &defs.budget.bonds;
    let years = u64::from(rules.years_without_loans);
    let debt = &mut state.countries.debt[country];
    debt.months_missed = 0;
    debt.bankruptcies += 1;
    debt.shut_until = state.days_elapsed + years * DAYS_PER_YEAR;
    let lenders: Vec<CountryId> = debt.loans.keys().copied().collect();
    for loan in debt.loans.values_mut() {
        loan.owed *= rules.kept_after_bankruptcy;
    }
    debt.loans.retain(|_, loan| loan.owed >= rules.smallest);
    for lender in lenders.into_iter().filter(|lender| *lender != country) {
        diplomacy::remember(state, [country, lender], rules.relations);
    }
    state.report(Interrupt::Bankrupt(country));
}

/// Pounds that a state wants to have at hand.
pub(crate) fn explain_reserve(
    state: &State,
    defs: &Defs,
    country: CountryId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let mut sum = Sum::new(out);
    let weekly = state.countries.averages[country].regular_spending;
    sum.add(Cause::RegularSpending, weekly);
    sum.scale(Cause::WeeksInReserve, defs.budget.reserve.weeks);
    sum.total()
}

/// Pounds a state owes, by the country of the lenders.
pub(crate) fn explain_debt(state: &State, country: CountryId, out: Option<&mut Vec<Term>>) -> f64 {
    let mut sum = Sum::new(out);
    for (lender, loan) in &state.countries.debt[country].loans {
        sum.add(Cause::LentBy(*lender), loan.owed);
    }
    sum.total()
}

/// The same in years of revenue. A state that earns nothing counts as one with a pound a week.
pub(crate) fn explain_debt_years(
    state: &State,
    country: CountryId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let yearly = state.countries.averages[country].revenue.max(1.0) * WEEKS_PER_YEAR;
    let mut sum = Sum::new(out);
    for (lender, loan) in &state.countries.debt[country].loans {
        sum.add(Cause::LentBy(*lender), loan.owed / yearly);
    }
    sum.total()
}

/// What lenders ask of a state today, as a share of a loan and a year.
pub(crate) fn explain_interest_asked(
    state: &State,
    defs: &Defs,
    country: CountryId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let rules = &defs.budget.bonds;
    let bankruptcies = state.countries.debt[country].bankruptcies;
    let counted = f64::from(bankruptcies.min(rules.bankruptcies_that_count));
    let years = explain_debt_years(state, country, None);
    let mut sum = Sum::new(out);
    sum.add(Cause::UsualInterest, rules.interest);
    sum.add(Cause::Debt, rules.interest_per_year_owed * years);
    sum.add(
        Cause::PastBankruptcies,
        rules.interest_per_bankruptcy * counted,
    );
    if sum.total() > rules.most_interest {
        sum.add(Cause::Limit, rules.most_interest - sum.total());
    }
    sum.total()
}
