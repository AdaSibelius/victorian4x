//! What the owners of a country build, whoever governs it.

use defs::{CountryId, Defs};

use super::industry::{projects, Plan};
use crate::economy;
use crate::state::State;

/// Of all these levels that they can pay for, the one that pays for itself the soonest after tax.
pub(super) fn invest(state: &mut State, defs: &Defs, country: CountryId, mut plans: Vec<Plan>) {
    let rules = &defs.livelihoods.owners;
    if projects(state, country) >= rules.projects as usize {
        return;
    }
    let most = economy::investable(state, defs, country);
    let tax = state.countries.rates[country].profit_tax;
    let weeks = |plan: &Plan| plan.weeks_to_pay_back(tax);
    plans.retain(|plan| plan.cost <= most && weeks(plan) <= rules.payback_weeks);
    let Some(plan) = plans
        .into_iter()
        .min_by(|a, b| weeks(a).total_cmp(&weeks(b)))
    else {
        return;
    };
    if let Some(place) = plan.work(state, defs, country) {
        economy::build_privately(state, defs, country, place, plan.cost);
    }
}
