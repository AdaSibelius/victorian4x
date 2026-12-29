//! The end of serfdom and slavery in countries that nobody plays (ADR-059).

use defs::{CountryId, Defs, LawId, WorldCommand};

use super::order;
use crate::command;
use crate::government::explain_clout;
use crate::state::State;

/// Clout of the interest groups times what they make of a law, above 0 for one they want.
fn backing(state: &State, defs: &Defs, country: CountryId, law: LawId) -> f64 {
    let stances = defs.governance.laws[law].stances.iter();
    let points =
        stances.map(|stance| explain_clout(state, country, stance.group, None) * stance.approval);
    points.sum()
}

/// Once those against it outweigh those for it, the law gives way to the one of its kind that has
/// the most behind it.
pub(super) fn end_bondage(state: &mut State, defs: &Defs, country: CountryId) {
    for law in state.countries.laws[country].each() {
        let effect = defs.governance.laws[law].effect;
        if !effect.is_bondage() || backing(state, defs, country, law) >= 0.0 {
            continue;
        }
        let enact = |law| WorldCommand::EnactLaw { country, law };
        let others = defs.governance.laws.ids().filter(|other| {
            defs.governance.laws[*other].effect.kind() == effect.kind()
                && command::check(state, defs, enact(*other)).is_ok()
        });
        let backing = |law: LawId| backing(state, defs, country, law);
        let best = others.max_by(|a, b| backing(*a).total_cmp(&backing(*b)).then(b.cmp(a)));
        if let Some(best) = best {
            order(state, defs, enact(best));
        }
    }
}
