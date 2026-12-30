//! Treaties between countries, and what each may do at the nodes of another.

mod access;
mod blocs;
mod customs;
mod debts;
mod frontiers;
mod nations;
mod offers;
mod relations;
mod rivalry;
mod standing;
mod treaties;

use defs::Defs;

use crate::state::State;

pub(crate) use access::{admits, open_to, Borders};
pub(crate) use blocs::Blocs;
pub(crate) use customs::{explain_tariff_rate, AllCustoms};
pub(crate) use debts::is_in_default;
pub(crate) use nations::Nations;
pub(crate) use offers::{
    explain_acceptance, explain_acceptance_from, explain_wish, explain_wish_from,
};
pub(crate) use relations::{explain_relations, remember};
pub(crate) use rivalry::rival_at_sea;
pub(crate) use standing::{is_great_power, Standing};
pub(crate) use treaties::{
    answer, break_partition, can_answer, can_end, can_propose, end, propose,
};

pub(crate) fn daily(state: &mut State, defs: &Defs) {
    treaties::expire(state, defs);
}

pub(crate) fn weekly(state: &mut State, defs: &Defs) {
    treaties::pay_reparations(state, defs);
    debts::serve(state, defs);
}

pub(crate) fn monthly(state: &mut State, defs: &Defs) {
    relations::forget(state, defs);
    rivalry::count_races(state, defs);
}
