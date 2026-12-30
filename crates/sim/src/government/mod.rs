//! What states decide and what comes of it: laws, politics, research, administration, colonies.

mod administration;
mod colonies;
mod laws;
mod politics;
mod research;

use defs::Defs;

use crate::state::State;

pub(crate) use administration::explain_bureaucracy;
pub(crate) use colonies::{
    abandon, bureaucracy_needed, claim, explain_growth as explain_colony_growth,
    explain_progress as explain_colony_progress, missing_supplies,
};
pub(crate) use laws::{
    allows_colonies, allows_slavery, business_terms, enact, explain_average_tariff, land_terms,
    tariff_limits, tax_limits, Limits,
};
pub(crate) use politics::{
    count as count_politics, explain_approval, explain_clout, explain_group_living,
    explain_group_real_wage, explain_unrest, recount_clout,
};
pub(crate) use research::{
    explain_branch_points, explain_points as explain_research_points,
    explain_progress as explain_tech_progress,
};

pub(crate) fn weekly(state: &mut State, defs: &Defs) {
    research::accrue(state, defs);
}

pub(crate) fn monthly(state: &mut State, defs: &Defs) {
    count_politics(state, defs);
    colonies::grow(state, defs);
}
