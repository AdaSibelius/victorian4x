//! Diplomatic plays: the first demands, the allies who are called, and the day they turn into war.

use std::collections::BTreeSet;

use defs::{Claim, CountryId, Defs, Demand, Demands, Interrupt, NodeId, Pact, WarId};

use super::{deals, sides};
use crate::diplomacy::{is_in_default, remember};
use crate::economy;
use crate::state::{Side, State, Treaty, TreatyPhase, TreatyTerms, War, WarPhase};
use crate::CommandRejection;

pub(crate) fn can_start(
    state: &State,
    defs: &Defs,
    country: CountryId,
    target: CountryId,
    demands: &Demands,
) -> Result<(), CommandRejection> {
    if country == target {
        return Err(CommandRejection::WithItself);
    }
    let engaged = |country| state.diplomacy.role_of(country).is_some();
    if engaged(country) || engaged(target) {
        return Err(CommandRejection::AlreadyEngaged);
    }
    if bound(state, country, target) {
        return Err(CommandRejection::BoundByTreaty);
    }
    if demands.is_empty() {
        return Err(CommandRejection::NothingDemanded);
    }
    can_demand(state, defs, |_| country, &[target], demands)
}

/// Whether all of this can be demanded of the countries `from`, each by the country that `by` names.
pub(super) fn can_demand(
    state: &State,
    defs: &Defs,
    by: impl Fn(Demand) -> CountryId,
    from: &[CountryId],
    demands: &Demands,
) -> Result<(), CommandRejection> {
    differ(demands)?;
    let is_port = |node| economy::is_port(defs, state, node);
    let mut each = demands.iter();
    each.try_for_each(|demand| can_grant(state, defs, by(demand), from, demand, is_port))
}

/// Nothing may be demanded twice, and only one thing of each node.
pub(super) fn differ(demands: &Demands) -> Result<(), CommandRejection> {
    let mut seen = Vec::new();
    for demand in demands.iter() {
        if seen.contains(&demand) || demand.node().is_some_and(|n| names(&seen, n)) {
            return Err(CommandRejection::DemandedTwice);
        }
        seen.push(demand);
    }
    Ok(())
}

/// Whether the countries `from` have what one of the others demands, and can part with it.
pub(super) fn can_grant(
    state: &State,
    defs: &Defs,
    by: CountryId,
    from: &[CountryId],
    demand: Demand,
    is_port: impl Fn(NodeId) -> bool,
) -> Result<(), CommandRejection> {
    if demand == Demand::DebtService && !from.iter().any(|id| is_in_default(state, *id, by)) {
        return Err(CommandRejection::NothingOwed);
    }
    let Some(node) = demand.node() else {
        return Ok(());
    };
    let owner = state.nodes.owner.get(node);
    let owner = owner.ok_or(CommandRejection::UnknownNode)?;
    let Some(owner) = owner.filter(|owner| from.contains(owner)) else {
        return Err(CommandRejection::NotTheirs);
    };
    match demand {
        Demand::Cession(_) if defs.scenario.countries[owner].capital == node => {
            Err(CommandRejection::Capital)
        }
        Demand::TreatyPort(_) if !is_port(node) => Err(CommandRejection::NoPort),
        _ => Ok(()),
    }
}

fn names(demands: &[Demand], node: NodeId) -> bool {
    demands.iter().any(|demand| demand.node() == Some(node))
}

/// Whether a treaty forbids two countries to fight each other.
pub(super) fn bound(state: &State, a: CountryId, b: CountryId) -> bool {
    state.diplomacy.in_force().any(|(_, treaty)| {
        let peaceful = matches!(
            treaty.terms,
            TreatyTerms::Truce
                | TreatyTerms::Pact(Pact::Defense | Pact::Alliance | Pact::Protection)
        );
        peaceful && treaty.binds(a, b)
    })
}

/// A country and the allies who would join it against another: those who are not bound to the
/// other side too, and have no part in another war. Only an alliance also backs demands, and a
/// great power stands by those it protects, but not they by it.
fn coalition(
    state: &State,
    leader: CountryId,
    enemy: CountryId,
    makes_demands: bool,
) -> Vec<CountryId> {
    let pacts: &[Pact] = if makes_demands {
        &[Pact::Alliance]
    } else {
        &[Pact::Alliance, Pact::Defense]
    };
    // Few countries have such pacts, so ask the treaties for the allies, not each country.
    let promised = state.diplomacy.in_force().filter_map(|(_, treaty)| {
        let ours = matches!(treaty.terms, TreatyTerms::Pact(pact) if pacts.contains(&pact));
        let [a, b] = treaty.countries;
        if !makes_demands && b == leader && treaty.terms == TreatyTerms::Pact(Pact::Protection) {
            return Some(a);
        }
        match (ours, a == leader, b == leader) {
            (true, true, false) => Some(b),
            (true, false, true) => Some(a),
            _ => None,
        }
    });
    let allies: BTreeSet<CountryId> = promised.collect();
    let others = allies.into_iter().filter(|other| {
        *other != enemy && !bound(state, *other, enemy) && state.diplomacy.role_of(*other).is_none()
    });
    std::iter::once(leader).chain(others).collect()
}

/// Both sides of the play or war between two countries, or else of the one that would follow if
/// the first made demands of the second.
pub(super) fn sides_between(state: &State, countries: [CountryId; 2]) -> [Vec<CountryId>; 2] {
    let [country, target] = countries;
    let conflict = state.diplomacy.role_of(country).and_then(|role| {
        let war = &state.diplomacy.wars[role.war];
        let other = war.side_of(target).filter(|side| *side != role.side)?;
        Some([role.side, other].map(|side| war.sides[side].members.clone()))
    });
    conflict.unwrap_or_else(|| {
        [
            coalition(state, country, target, true),
            coalition(state, target, country, false),
        ]
    })
}

/// The allies of both are called to join them.
pub(crate) fn start(
    state: &mut State,
    defs: &Defs,
    country: CountryId,
    target: CountryId,
    demands: Demands,
) {
    let called = sides_between(state, [country, target]);
    let war = open(state, defs, [country, target], &demands);
    for (side, allies) in called.into_iter().enumerate() {
        for ally in allies.into_iter().skip(1) {
            sides::call(state, war, side, ally);
        }
    }
}

/// The first country makes demands of the second, and nobody is called to help either.
pub(super) fn open(
    state: &mut State,
    defs: &Defs,
    countries: [CountryId; 2],
    demands: &Demands,
) -> WarId {
    let mut sides = countries.map(Side::led_by);
    let by = countries[0];
    let claims = demands.iter().map(|demand| Claim { by, demand });
    sides[0].claims = claims.collect();
    let war_on = state.days_elapsed + u64::from(defs.diplomacy.plays.days);
    let war = state.diplomacy.wars.push(War {
        sides,
        phase: WarPhase::Play { war_on },
        deal: None,
    });
    let points = defs.diplomacy.relations.demands_made;
    remember(state, countries, points);
    state.report(Interrupt::DemandsMade(war));
    war
}

/// The leader of either side may end a play with a declaration of war.
pub(crate) fn can_declare(
    state: &State,
    country: CountryId,
    war: WarId,
) -> Result<(), CommandRejection> {
    super::led_side(state, country, war)?;
    sides::before_war(state, war).map(|_| ())
}

/// Allies who did not answer their call have refused it. All treaties between the two sides end,
/// and so do their proposals and what they offered each other for peace.
pub(crate) fn declare(state: &mut State, defs: &Defs, war: WarId) {
    for side in [0, 1] {
        state.diplomacy.wars[war].sides[side].offer = None;
        let called = std::mem::take(&mut state.diplomacy.wars[war].sides[side].called);
        // Whoever got into a conflict of its own since cannot come.
        let free = |ally: &CountryId| state.diplomacy.role_of(*ally).is_none();
        let free: BTreeSet<CountryId> = called.into_iter().filter(free).collect();
        state.diplomacy.wars[war].sides[side].called = free.clone();
        for ally in free {
            sides::refuse(state, defs, ally, war);
        }
    }
    let since = state.days_elapsed;
    state.diplomacy.wars[war].phase = WarPhase::Fought { since };
    for pair in opponents(&state.diplomacy.wars[war]) {
        let treaties = state.diplomacy.treaties.iter_mut();
        for treaty in treaties.filter(|treaty| treaty.binds(pair[0], pair[1])) {
            treaty.phase = TreatyPhase::Over;
        }
        remember(state, pair, defs.diplomacy.relations.war_fought);
    }
    state.report(Interrupt::WarDeclared(war));
}

/// Every pair of countries on opposite sides.
pub(super) fn opponents(war: &War) -> Vec<[CountryId; 2]> {
    let [first, second] = &war.sides;
    let pairs = first
        .members
        .iter()
        .flat_map(|a| second.members.iter().map(move |b| [*a, *b]));
    pairs.collect()
}

pub(super) fn meet_deadlines(state: &mut State, defs: &Defs) {
    let today = state.days_elapsed;
    for war in state.diplomacy.wars.ids() {
        let conflict = &state.diplomacy.wars[war];
        match (&conflict.deal, conflict.phase.war_on()) {
            (Some(deal), Some(_)) if deal.until <= today => deals::expire(state, defs, war),
            (None, Some(war_on)) if war_on <= today => declare(state, defs, war),
            _ => {}
        }
    }
}

/// Everyone on both sides keeps the peace for some years, except those who did not agree to it.
pub(super) fn sign_truce(state: &mut State, defs: &Defs, war: WarId, without: &[CountryId]) {
    let until = state.days_elapsed + u64::from(defs.diplomacy.plays.truce_days);
    let agreed = |pair: &[CountryId; 2]| !pair.iter().any(|country| without.contains(country));
    let pairs = opponents(&state.diplomacy.wars[war]);
    for countries in pairs.into_iter().filter(agreed) {
        state.diplomacy.treaties.push(Treaty {
            terms: TreatyTerms::Truce,
            countries,
            phase: TreatyPhase::InForce { until: Some(until) },
        });
    }
}
