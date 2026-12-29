//! The savings of all owners of a country, taken together: businesses, states, and banks deal with
//! them as one.

use defs::{CountryId, Defs, IdVec, PopId};

use super::livings::is_owner;
use crate::state::{Savings, State};

/// Where pops write down why their savings changed.
pub(super) type Entry = fn(&mut Savings) -> &mut f64;

/// The owners of every country.
pub(super) fn owners(state: &State, defs: &Defs) -> IdVec<CountryId, Vec<PopId>> {
    let countries = state.countries.treasury.iter();
    let mut owners: IdVec<_, _> = countries.map(|_| Vec::new()).collect();
    let pops = state.pops.node.ids();
    for pop in pops.filter(|pop| is_owner(state, defs, *pop)) {
        if let Some(country) = state.nodes.owner[state.pops.node[pop]] {
            owners[country].push(pop);
        }
    }
    owners
}

pub(super) fn savings(state: &State, owners: &[PopId]) -> f64 {
    owners.iter().map(|pop| state.pops.wealth[*pop]).sum()
}

pub(super) fn people(state: &State, owners: &[PopId]) -> f64 {
    owners.iter().map(|pop| state.pops.size[*pop]).sum()
}

/// Take `pounds`, no more than they have, from owners by what each of them has.
pub(super) fn collect(state: &mut State, owners: &[PopId], pounds: f64, entry: Entry) {
    let all = savings(state, owners);
    if all <= 0.0 {
        return;
    }
    for pop in owners {
        let part = state.pops.wealth[*pop] * pounds / all;
        state.pops.wealth[*pop] -= part;
        *entry(&mut state.pops.savings[*pop]) -= part;
    }
}

/// Give all of these people, of whom there are some, the same part of `pounds`.
pub(super) fn hand_out(state: &mut State, pops: &[PopId], pounds: f64, entry: Entry) {
    let people = people(state, pops);
    for pop in pops {
        let part = pounds * state.pops.size[*pop] / people;
        state.pops.wealth[*pop] += part;
        *entry(&mut state.pops.savings[*pop]) += part;
    }
}
