//! How a treasury sets its own rates (ADR-062).

use defs::{CountryId, Defs, RateSteps};

use crate::command;
use crate::economy::{explain_debt_years, explain_reserve};
use crate::state::State;

const WEEKS_PER_YEAR: f64 = 52.0;

/// Once a month, one step of one tax toward a surplus that leads to the debt it aims for. The tax
/// with the least load rises, and the one with the most falls. Once none can move any further, the
/// poor get more, or less. If they get less than usual, that comes back before any tax falls.
pub(super) fn set_rates(state: &mut State, defs: &Defs, country: CountryId) {
    if !state.countries.automated[country] {
        return;
    }
    let rules = &defs.budget.automation;
    let averages = state.countries.averages[country];
    if averages.revenue <= 0.0 {
        return;
    }
    let surplus = 1.0 - averages.regular_spending / averages.revenue;
    let missing = wanted_surplus(state, defs, country) - surplus;
    if missing.abs() <= rules.tolerance {
        return;
    }
    let raise = missing > 0.0;
    let load = |steps: &RateSteps| state.countries.rates[country][steps.rate] / steps.most;
    let taxes = rules.taxes.iter();
    let movable =
        taxes.filter_map(|steps| Some((steps, next(state, defs, country, steps, raise)?)));
    let chosen = if raise {
        movable.min_by(|(a, _), (b, _)| load(a).total_cmp(&load(b)))
    } else {
        movable.max_by(|(a, _), (b, _)| load(a).total_cmp(&load(b)))
    };
    let relief = || {
        Some((
            &rules.relief,
            next(state, defs, country, &rules.relief, !raise)?,
        ))
    };
    let given = state.countries.rates[country][rules.relief.rate];
    let next = if !raise && given < rules.usual_relief {
        relief()
    } else {
        chosen.or_else(relief)
    };
    if let Some((steps, value)) = next {
        let rate = steps.rate;
        state.countries.rates[country][rate] = value;
    }
}

/// As a share of revenue: more of it the further the debt is above the aim. Money that lies idle in
/// the treasury counts against the debt.
fn wanted_surplus(state: &State, defs: &Defs, country: CountryId) -> f64 {
    let (rules, reserve) = (&defs.budget.automation, &defs.budget.reserve);
    let most = reserve.repay_above * explain_reserve(state, defs, country, None);
    let idle = (state.countries.treasury[country] - most).max(0.0);
    let yearly = state.countries.averages[country].revenue * WEEKS_PER_YEAR;
    let owed = explain_debt_years(state, country, None) - idle / yearly;
    let wanted = rules.speed * (owed - rules.debt_years);
    wanted.clamp(-rules.most_surplus, rules.most_surplus)
}

/// The rate after one step up or down, unless it is at its end already. The law of the country may
/// stop it earlier than the rules do.
pub(super) fn next(
    state: &State,
    defs: &Defs,
    country: CountryId,
    steps: &RateSteps,
    raise: bool,
) -> Option<f64> {
    let [least, most] = command::bounds(state, defs, country, steps.rate);
    let rate = state.countries.rates[country][steps.rate];
    let next = if raise {
        (rate + steps.step).min(steps.most.min(most))
    } else {
        (rate - steps.step).max(steps.least.max(least))
    };
    // Whole thousandths, as commands have them.
    let next = (next * 1000.0).round() / 1000.0;
    let moves = if raise { next > rate } else { next < rate };
    moves.then_some(next)
}
