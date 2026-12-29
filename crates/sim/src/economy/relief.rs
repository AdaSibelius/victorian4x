//! What states do for people without a living.

use defs::{Defs, IdVec, NodeId, PopId, Posting};

use super::basket_cost;
use super::livings::idle;
use super::roster::Roster;
use crate::state::{Source, State};

/// Everyone who found no living this week gets a share of what basic needs cost for them and those who
/// would live on their wages. A state pays from what it has. If that does not reach, all get
/// the same part of it.
pub(super) fn relieve(state: &mut State, defs: &Defs, roster: &Roster) {
    let mut due: IdVec<_, _> = state.countries.rates.iter().map(|_| Vec::new()).collect();
    for node in state.nodes.owner.ids() {
        let Some(country) = state.governor(node) else {
            continue;
        };
        let share = state.countries.rates[country].poor_relief;
        if share > 0.0 {
            due[country].extend(needs(state, defs, roster, node, share));
        }
    }
    for (country, due) in due.ids().zip(due.iter()) {
        let bill: f64 = due.iter().map(|(_, pounds)| pounds).sum();
        let funds = state.countries.treasury[country].max(0.0);
        let paid = if bill > funds { funds / bill } else { 1.0 };
        for (pop, pounds) in due {
            let pounds = pounds * paid;
            state.pops.wealth[*pop] += pounds;
            state.pops.savings[*pop].relief += pounds;
            let source = Source::Pop(*pop);
            let countries = &mut state.countries;
            countries.post(country, Posting::PoorRelief, source, -pounds);
        }
    }
}

/// This share of the basic needs of those at a node without a living, in pounds, by pop.
fn needs(
    state: &State,
    defs: &Defs,
    roster: &Roster,
    node: NodeId,
    share: f64,
) -> Vec<(PopId, f64)> {
    let price = &state.nodes.market[node].price;
    let pops = roster.pops[node].iter();
    let needs = pops.map(|pop| {
        let needs = &defs.professions[state.pops.profession[*pop]].basic_needs;
        let people = idle(state, defs, *pop) / defs.economy.labor.workforce_share;
        (*pop, share * people * basket_cost(needs, price) / 1000.0)
    });
    needs.filter(|(_, pounds)| *pounds > 0.0).collect()
}
