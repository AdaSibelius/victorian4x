//! What countries think of each other.

use defs::{Cause, Concert, CountryId, Defs, Term};

use super::customs::average_rate;
use crate::explain::Sum;
use crate::state::{State, TreatyTerms};

/// Points, the same both ways. 0 is indifference.
pub(crate) fn explain_relations(
    state: &State,
    defs: &Defs,
    a: CountryId,
    b: CountryId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let rules = &defs.diplomacy.relations;
    let mut sum = Sum::new(out);
    for (id, treaty) in state.diplomacy.in_force() {
        if let (TreatyTerms::Pact(pact), true) = (treaty.terms, treaty.binds(a, b)) {
            let points = defs.diplomacy.terms(pact).relations;
            sum.add(Cause::Treaty(id), points);
        }
    }
    let charged = [[a, b], [b, a]].map(|pair| average_rate(state, defs, pair));
    let mean = (charged[0] + charged[1]) / 2.0;
    sum.add(Cause::TariffsBetween, -rules.tariffs * mean);
    let grudge = state.diplomacy.grudges.get(&(a.min(b), a.max(b)));
    if let Some(points) = grudge {
        sum.add(Cause::PastDeeds, -points);
    }
    let pair = (a.min(b), a.max(b));
    if state.diplomacy.naval_races.contains(&pair) {
        let points = defs.diplomacy.pressure.naval_race;
        sum.add(Cause::Concert(Concert::NavalRace), -points);
    }
    if state.diplomacy.war_between(a, b).is_some() {
        sum.add(Cause::AtWar, -rules.at_war);
    }
    sum.total()
}

/// Past deeds cost two countries some more points.
pub(crate) fn remember(state: &mut State, [a, b]: [CountryId; 2], points: f64) {
    let pair = (a.min(b), a.max(b));
    *state.diplomacy.grudges.entry(pair).or_default() += points;
}

pub(super) fn forget(state: &mut State, defs: &Defs) {
    let kept = 1.0 - defs.diplomacy.relations.fading_per_month;
    for points in state.diplomacy.grudges.values_mut() {
        *points *= kept;
    }
}
