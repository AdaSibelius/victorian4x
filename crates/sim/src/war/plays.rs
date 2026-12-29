//! Diplomatic plays: demands, the allies who take sides, and the day they turn into war.

use std::collections::BTreeSet;

use defs::{CountryId, Defs, Demand, Demands, Interrupt, NodeId, Pact, WarId};

use crate::diplomacy::remember;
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
    if demands.iter().next().is_none() {
        return Err(CommandRejection::NothingDemanded);
    }
    can_demand(state, defs, &[target], demands)
}

/// Whether all of this can be demanded of the countries `from`.
pub(super) fn can_demand(
    state: &State,
    defs: &Defs,
    from: &[CountryId],
    demands: &Demands,
) -> Result<(), CommandRejection> {
    let mut seen = Vec::new();
    for demand in demands.iter() {
        if seen.contains(&demand) || demand.node().is_some_and(|n| names(&seen, n)) {
            return Err(CommandRejection::DemandedTwice);
        }
        seen.push(demand);
        let is_port = |node| economy::is_port(defs, state, node);
        can_grant(state, defs, from, demand, is_port)?;
    }
    Ok(())
}

/// Whether the countries `from` have what is demanded, and can part with it.
pub(super) fn can_grant(
    state: &State,
    defs: &Defs,
    from: &[CountryId],
    demand: Demand,
    is_port: impl Fn(NodeId) -> bool,
) -> Result<(), CommandRejection> {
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
fn bound(state: &State, a: CountryId, b: CountryId) -> bool {
    state.diplomacy.in_force().any(|(_, treaty)| {
        let peaceful = matches!(
            treaty.terms,
            TreatyTerms::Truce | TreatyTerms::Pact(Pact::Defense | Pact::Alliance)
        );
        peaceful && treaty.binds(a, b)
    })
}

/// A country and the allies who would join it against another: those who are not bound to the
/// other side too, and have no part in another war. Only an alliance also backs demands.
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

/// Allies of both sides join.
pub(crate) fn start(
    state: &mut State,
    defs: &Defs,
    country: CountryId,
    target: CountryId,
    demands: Demands,
) {
    let sides = sides_between(state, [country, target]).map(|members| Side {
        members,
        losses: 0.0,
        trade_stopped: 0.0,
        offer: None,
    });
    let war_on = state.days_elapsed + u64::from(defs.diplomacy.plays.days);
    let war = state.diplomacy.wars.push(War {
        sides,
        demands,
        phase: WarPhase::Play { war_on },
    });
    let points = defs.diplomacy.relations.demands_made;
    remember(state, [country, target], points);
    state.report(Interrupt::DemandsMade(war));
}

/// The leader of either side may end a play with a declaration of war.
pub(crate) fn can_declare(
    state: &State,
    country: CountryId,
    war: WarId,
) -> Result<(), CommandRejection> {
    super::led_side(state, country, war)?;
    match state.diplomacy.wars[war].phase {
        WarPhase::Play { .. } => Ok(()),
        _ => Err(CommandRejection::AtWarAlready),
    }
}

/// All treaties between the two sides end, and so do their proposals.
pub(crate) fn declare(state: &mut State, defs: &Defs, war: WarId) {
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
        if matches!(state.diplomacy.wars[war].phase, WarPhase::Play { war_on } if war_on <= today) {
            declare(state, defs, war);
        }
    }
}

/// Everyone who fought keeps the peace for some years.
pub(super) fn sign_truce(state: &mut State, defs: &Defs, war: WarId) {
    let until = state.days_elapsed + u64::from(defs.diplomacy.plays.truce_days);
    for countries in opponents(&state.diplomacy.wars[war]) {
        state.diplomacy.treaties.push(Treaty {
            terms: TreatyTerms::Truce,
            countries,
            phase: TreatyPhase::InForce { until: Some(until) },
        });
    }
}
