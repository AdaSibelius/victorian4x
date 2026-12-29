//! What the owners of a country build, whoever governs it.

use defs::{CountryId, Defs, Work, WorldCommand};

use super::industry::{new_levels, projects, Plan};
use crate::state::State;
use crate::{command, economy};

/// Of all levels that they can pay for, the one that pays for itself the soonest.
pub(super) fn invest(state: &mut State, defs: &Defs, country: CountryId) {
    let rules = &defs.livelihoods.owners;
    if projects(state, country) >= rules.projects as usize {
        return;
    }
    let most = economy::investable(state, defs, country);
    let weeks = Plan::weeks_to_pay_back;
    let mut plans = new_levels(state, defs, country);
    plans.retain(|plan| plan.cost <= most && weeks(plan) <= rules.payback_weeks);
    let Some(plan) = plans
        .into_iter()
        .min_by(|a, b| weeks(a).total_cmp(&weeks(b)))
    else {
        return;
    };
    let WorldCommand::Build { node, building, .. } = plan.command else {
        unreachable!("new levels are built");
    };
    if let Ok(method) = command::method_to_build(state, defs, country, node, building) {
        let work = Work::Building {
            building_type: building,
            method,
        };
        economy::build_privately(state, defs, country, (node, work), plan.cost);
    }
}
