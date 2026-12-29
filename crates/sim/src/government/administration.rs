//! Bureaucracy: what officials can handle, and what keeps them busy.

use defs::{Cause, CountryId, Defs, PopId, Term};

use super::colonies;
use crate::economy::explain_population;
use crate::explain::Sum;
use crate::state::State;

/// Bureaucracy that a state has to spare. Below 0, its colonies get less than they need.
pub(crate) fn explain_bureaucracy(
    state: &State,
    defs: &Defs,
    country: CountryId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let mut sum = Sum::new(out);
    before_colonies(&mut sum, state, defs, country);
    for (node, colony) in state.nodes.colony.ids().zip(state.nodes.colony.iter()) {
        if colony.as_ref().is_some_and(|c| c.country == country) {
            let needed = colonies::bureaucracy_needed(state, defs, country);
            sum.add(Cause::ColonyAt(node), -needed);
        }
    }
    sum.total()
}

/// Share of the bureaucracy needed by all colonies of a country that it can provide.
pub(super) fn share_for_colonies(state: &State, defs: &Defs, country: CountryId) -> f64 {
    let mut sum = Sum::new(None);
    before_colonies(&mut sum, state, defs, country);
    let colonies = state.nodes.colony.iter().flatten();
    let count = colonies.filter(|colony| colony.country == country).count();
    let needed = count as f64 * colonies::bureaucracy_needed(state, defs, country);
    if needed > 0.0 {
        (sum.total() / needed).clamp(0.0, 1.0)
    } else {
        1.0
    }
}

/// What officials provide, less what governing the people at home takes.
fn before_colonies(sum: &mut Sum, state: &State, defs: &Defs, country: CountryId) {
    let rules = &defs.governance.administration;
    let pops = &state.pops;
    let owns = |node| state.nodes.owner[node] == Some(country);
    let free = |pop: &PopId| !pops.enslaved[*pop] && owns(pops.node[*pop]);
    for pop in pops.node.ids().filter(free) {
        let mut officials = rules.officials.iter();
        if let Some(rate) = officials.find(|o| o.profession == pops.profession[pop]) {
            sum.add(Cause::Pop(pop), pops.size[pop] / 1000.0 * rate.amount);
        }
    }
    for bonus in &rules.tech_bonuses {
        if state.countries.techs[country].contains(&bonus.tech) {
            sum.scale(Cause::Tech(bonus.tech), 1.0 + bonus.bonus);
        }
    }
    let mut people = Vec::new();
    explain_population(state, country, Some(&mut people));
    for term in people {
        if let Cause::Node(node) = term.cause {
            let needed = term.amount / 1000.0 * rules.per_thousand_governed;
            sum.add(Cause::Governing(node), -needed);
        }
    }
}
