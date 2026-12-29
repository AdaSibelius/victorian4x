//! What commands about rates and bonds require and do.

use defs::{CountryId, Defs, Rate};

use super::{known_country, CommandRejection};
use crate::economy;
use crate::government::tax_limits;
use crate::state::State;

type Checked = Result<(), CommandRejection>;

pub(super) fn rate(
    state: &State,
    defs: &Defs,
    country: CountryId,
    rate: Rate,
    value: f64,
) -> Checked {
    known_country(defs, country)?;
    let rules = defs.budget.rates[rate];
    if !(rules.least..=rules.most).contains(&value) {
        return Err(match rate {
            Rate::IncomeTax => CommandRejection::TaxAboveIncome,
            _ => CommandRejection::RateOutOfRange,
        });
    }
    if rate == Rate::IncomeTax && !tax_limits(defs, state.countries.laws[country]).allow(value) {
        return Err(CommandRejection::AgainstTheLaw);
    }
    Ok(())
}

/// The least and the most that the rules and the laws of a country allow.
pub(crate) fn bounds(state: &State, defs: &Defs, country: CountryId, rate: Rate) -> [f64; 2] {
    let rules = defs.budget.rates[rate];
    let bounds = [rules.least, rules.most];
    match rate {
        Rate::IncomeTax => {
            let limits = tax_limits(defs, state.countries.laws[country]);
            bounds.map(|bound| limits.nearest(bound))
        }
        _ => bounds,
    }
}

/// A rate chosen by hand stays what it is. A law enacted earlier on the same day may forbid it.
pub(super) fn set_rate(state: &mut State, defs: &Defs, country: CountryId, rate: Rate, value: f64) {
    let [least, most] = bounds(state, defs, country, rate);
    state.countries.rates[country][rate] = value.clamp(least, most);
    state.countries.automated[country] = false;
}

pub(super) fn borrow(state: &State, defs: &Defs, country: CountryId) -> Checked {
    known_country(defs, country)?;
    if economy::has_credit(state, defs, country) {
        Ok(())
    } else {
        Err(CommandRejection::NoCredit)
    }
}

pub(super) fn repay(state: &State, defs: &Defs, country: CountryId) -> Checked {
    known_country(defs, country)?;
    if state.countries.debt[country].loans.is_empty() {
        return Err(CommandRejection::NoDebt);
    }
    Ok(())
}
