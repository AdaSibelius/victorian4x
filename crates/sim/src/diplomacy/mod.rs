//! Treaties between countries, and what each may do at the nodes of another.

mod access;
mod relations;
mod treaties;

use defs::Defs;

use crate::state::State;

pub(crate) use access::{admits, may_pass, may_trade};
pub(crate) use relations::{explain_acceptance, explain_relations, remember};
pub(crate) use treaties::{
    answer, can_answer, can_end, can_propose, duty_rate, end, explain_tariff_rate, propose,
};

pub(crate) fn daily(state: &mut State) {
    treaties::expire(state);
}

pub(crate) fn weekly(state: &mut State, defs: &Defs) {
    treaties::pay_reparations(state, defs);
}

pub(crate) fn monthly(state: &mut State, defs: &Defs) {
    relations::forget(state, defs);
}
