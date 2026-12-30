//! Treaties between countries, and what each may do at the nodes of another.

mod access;
mod blocs;
mod customs;
mod nations;
mod offers;
mod relations;
mod standing;
mod treaties;

use defs::Defs;

use crate::state::State;

pub(crate) use access::{admits, Borders};
pub(crate) use blocs::Blocs;
pub(crate) use customs::{explain_tariff_rate, AllCustoms};
pub(crate) use nations::Nations;
pub(crate) use offers::{
    explain_acceptance, explain_acceptance_from, explain_wish, explain_wish_from,
};
pub(crate) use relations::{explain_relations, remember};
pub(crate) use standing::{is_great_power, Standing};
pub(crate) use treaties::{answer, can_answer, can_end, can_propose, end, propose};

pub(crate) fn daily(state: &mut State, defs: &Defs) {
    treaties::expire(state, defs);
}

pub(crate) fn weekly(state: &mut State, defs: &Defs) {
    treaties::pay_reparations(state, defs);
}

pub(crate) fn monthly(state: &mut State, defs: &Defs) {
    relations::forget(state, defs);
}
