//! What countries think of each other, and what they would agree to.

use defs::{Cause, CountryId, Defs, Pact, Term};

use super::treaties::tariff_rates;
use crate::explain::Sum;
use crate::forces;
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
            let points = defs.diplomacy.pacts.terms(pact).relations;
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
    if state.diplomacy.war_between(a, b).is_some() {
        sum.add(Cause::AtWar, -rules.at_war);
    }
    sum.total()
}

/// The mean over all goods of what the first country charges the second.
fn average_rate(state: &State, defs: &Defs, countries: [CountryId; 2]) -> f64 {
    let rates = tariff_rates(state, defs, countries);
    rates.iter().sum::<f64>() / rates.len() as f64
}

/// How much `partner` wants a pact that `country` offers. From 0 on, it is worth signing.
pub(crate) fn explain_acceptance(
    state: &State,
    defs: &Defs,
    [country, partner]: [CountryId; 2],
    pact: Pact,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let relations = explain_relations(state, defs, country, partner, None);
    let power = |country| forces::national_power(state, defs, country);
    explain_acceptance_from(state, defs, [country, partner], pact, relations, power, out)
}

/// The same, once the relations between the two and the `power` of each country are known.
pub(crate) fn explain_acceptance_from(
    state: &State,
    defs: &Defs,
    [country, partner]: [CountryId; 2],
    pact: Pact,
    relations: f64,
    power: impl Fn(CountryId) -> f64,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let rules = &defs.diplomacy.pacts;
    let mut sum = Sum::new(out);
    sum.add(Cause::Relations, rules.relations_weight * relations);
    sum.add(Cause::PactItself, rules.terms(pact).appeal);
    match pact {
        Pact::Trade => {
            let saved = average_rate(state, defs, [country, partner]);
            let given = average_rate(state, defs, [partner, country]);
            sum.add(
                Cause::TariffsBetween,
                rules.tariffs_weight * (saved - given),
            );
        }
        Pact::Transit => {}
        Pact::Defense | Pact::Alliance => {
            let [theirs, ours] = [country, partner].map(power);
            if theirs > 0.0 {
                let share = theirs / (theirs + ours);
                sum.add(Cause::MilitaryStrength, rules.strength_weight * share);
            }
        }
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
