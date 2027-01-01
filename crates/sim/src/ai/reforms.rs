//! The end of serfdom and slavery, and the laws about companies, in countries that nobody plays
//! (ADR-059, ADR-069, ADR-091).

use defs::{CountryId, Defs, LawId, LawKind, WorldCommand};

use super::order;
use crate::command;
use crate::dice::uniform;
use crate::government::explain_clout;
use crate::state::State;

/// The chance at every New Year that serfdom or slavery ends, for each point by which those against
/// it outweigh those for it. How many points they are is up to the stances in `governance.ron`.
const CHANCE_PER_POINT: f64 = 0.02;

/// Clout of the interest groups times what they make of a law, above 0 for one they want.
fn backing(state: &State, defs: &Defs, country: CountryId, law: LawId) -> f64 {
    let stances = defs.governance.laws[law].stances.iter();
    let points =
        stances.map(|stance| explain_clout(state, country, stance.group, None) * stance.approval);
    points.sum()
}

/// Once those against serfdom or slavery outweigh those for it, the law may give way at any New Year
/// to the one of its kind that has the most behind it, the sooner the more they do. A law about
/// companies does so as soon as another has more.
pub(super) fn reform(state: &mut State, defs: &Defs, country: CountryId) {
    for law in state.countries.laws[country].each() {
        let effect = defs.governance.laws[law].effect;
        let present = backing(state, defs, country, law);
        let least = match effect.kind() {
            LawKind::Business => present,
            _ if effect.is_bondage() && uniform(&mut state.rng) < -present * CHANCE_PER_POINT => {
                f64::NEG_INFINITY
            }
            _ => continue,
        };
        let enact = |law| WorldCommand::EnactLaw { country, law };
        let others = defs.governance.laws.ids().filter(|other| {
            defs.governance.laws[*other].effect.kind() == effect.kind()
                && command::check(state, defs, enact(*other)).is_ok()
        });
        let backing = |law: LawId| backing(state, defs, country, law);
        let best = others.max_by(|a, b| backing(*a).total_cmp(&backing(*b)).then(b.cmp(a)));
        if let Some(best) = best.filter(|best| backing(*best) > least) {
            order(state, defs, enact(best));
        }
    }
}
