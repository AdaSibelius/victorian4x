//! Treaties between countries, and what each may do at the nodes of another.

mod access;
mod relations;
mod standing;
mod treaties;

use defs::Defs;

use crate::state::State;

pub(crate) use access::{admits, Borders};
pub(crate) use relations::{
    explain_acceptance, explain_acceptance_from, explain_relations, remember,
};
pub(crate) use standing::{is_great_power, Standing};
pub(crate) use treaties::{
    answer, can_answer, can_end, can_propose, end, explain_after_pact, explain_tariff_rate, propose,
};

pub(crate) fn daily(state: &mut State, defs: &Defs) {
    treaties::expire(state, defs);
}

pub(crate) fn weekly(state: &mut State, defs: &Defs) {
    treaties::pay_reparations(state, defs);
}

pub(crate) fn monthly(state: &mut State, defs: &Defs) {
    relations::forget(state, defs);
}
