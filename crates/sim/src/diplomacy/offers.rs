//! What countries make of a pact: those who are asked, and those who would offer it.

use defs::{Cause, Concert, CountryId, Defs, Pact, Term};

use super::customs::average_rate;
use super::{explain_relations, Blocs, Nations};
use crate::explain::Sum;
use crate::state::State;

/// How much `partner` wants a pact that `country` offers. From 0 on, it is worth signing.
pub(crate) fn explain_acceptance(
    state: &State,
    defs: &Defs,
    nations: &Nations,
    [country, partner]: [CountryId; 2],
    pact: Pact,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let relations = explain_relations(state, defs, country, partner, None);
    explain_acceptance_from(
        state,
        defs,
        nations,
        [country, partner],
        pact,
        relations,
        out,
    )
}

/// The same, once the relations between the two are known.
pub(crate) fn explain_acceptance_from(
    state: &State,
    defs: &Defs,
    nations: &Nations,
    [country, partner]: [CountryId; 2],
    pact: Pact,
    relations: f64,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let rules = &defs.diplomacy.pacts;
    let mut sum = Sum::new(out);
    sum.add(Cause::Relations, rules.relations_weight * relations);
    sum.add(Cause::PactItself, defs.diplomacy.terms(pact).appeal);
    if matches!(pact, Pact::Trade | Pact::CustomsUnion) {
        let saved = average_rate(state, defs, [country, partner]);
        let given = average_rate(state, defs, [partner, country]);
        let points = rules.tariffs_weight * (saved - given);
        sum.add(Cause::TariffsBetween, points);
    }
    if matches!(pact, Pact::Defense | Pact::Alliance | Pact::Protection) {
        let share = nations.standing.share_of_power(country, partner);
        sum.add(Cause::MilitaryStrength, rules.strength_weight * share);
    }
    if pact == Pact::Protection {
        let own = nations.standing.share_of_wages(partner, country);
        let points = defs.diplomacy.blocs.self_reliance * own;
        sum.add(Cause::Concert(Concert::SelfReliance), -points);
    }
    if pact == Pact::CustomsUnion {
        let share = nations.standing.share_of_wages(country, partner);
        let points = defs.diplomacy.blocs.market_weight * share;
        sum.add(Cause::Concert(Concert::MarketSize), points);
    }
    if pact == Pact::Partition {
        let share = nations.frontiers.share(partner, country);
        let points = defs.diplomacy.pressure.frontiers_weight * share;
        sum.add(Cause::Concert(Concert::Frontiers), points);
    }
    closeness(state, defs, nations, [country, partner], pact, &mut sum);
    sum.total()
}

/// How much `country` wants a pact that it offers itself.
pub(crate) fn explain_wish(
    state: &State,
    defs: &Defs,
    nations: &Nations,
    [country, partner]: [CountryId; 2],
    pact: Pact,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    if !pact.has_leader() {
        return explain_acceptance(state, defs, nations, [partner, country], pact, out);
    }
    let relations = explain_relations(state, defs, country, partner, None);
    explain_wish_from(
        state,
        defs,
        nations,
        [country, partner],
        pact,
        relations,
        out,
    )
}

/// What it is worth to lead another country, once the relations between the two are known.
pub(crate) fn explain_wish_from(
    state: &State,
    defs: &Defs,
    nations: &Nations,
    [leader, follower]: [CountryId; 2],
    pact: Pact,
    relations: f64,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let rules = &defs.diplomacy.blocs;
    let mut sum = Sum::new(out);
    let relations = defs.diplomacy.pacts.relations_weight * relations;
    sum.add(Cause::Relations, relations);
    sum.add(Cause::Concert(Concert::BurdenOfLeading), -rules.burden);
    let followers = Blocs::new(state).followers(leader, pact);
    if followers > 0 {
        let points = rules.per_follower * followers as f64;
        sum.add(Cause::Concert(Concert::OtherFollowers), -points);
    }
    closeness(state, defs, nations, [leader, follower], pact, &mut sum);
    sum.total()
}

/// Blocs are for neighbors, and a sphere is the first step to a customs union.
fn closeness(
    state: &State,
    defs: &Defs,
    nations: &Nations,
    [leader, follower]: [CountryId; 2],
    pact: Pact,
    sum: &mut Sum,
) {
    let rules = &defs.diplomacy.blocs;
    if !pact.has_leader() {
        return;
    }
    if let Some(points) = nations.closeness(defs, [leader, follower]) {
        sum.add(Cause::Concert(Concert::Neighbors), points);
    }
    let patron = Blocs::new(state).patron(follower);
    if pact == Pact::CustomsUnion && patron.is_some_and(|(id, _)| id == leader) {
        sum.add(Cause::Concert(Concert::Protected), rules.protected);
    }
}
