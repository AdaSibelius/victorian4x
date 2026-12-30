//! How treaties come about and end, and what they pay.

use defs::{CountryId, Defs, Interrupt, NodeId, Pact, Posting, TreatyId};

use super::{explain_wish, remember, Blocs, Nations};
use crate::state::{Diplomacy, Source, State, Treaty, TreatyPhase, TreatyTerms};
use crate::CommandRejection;

/// Whether two countries could sign a pact today that the first one offers, and leads if it is a
/// bloc.
fn can_agree(
    state: &State,
    defs: &Defs,
    a: CountryId,
    b: CountryId,
    pact: Pact,
) -> Result<(), CommandRejection> {
    let diplomacy = &state.diplomacy;
    if a == b {
        return Err(CommandRejection::WithItself);
    }
    if let (Some(a), Some(b)) = (diplomacy.role_of(a), diplomacy.role_of(b)) {
        if a.war == b.war && a.side != b.side {
            return Err(CommandRejection::Opponents);
        }
    }
    match diplomacy.pact(a, b, pact) {
        Some(_) => Err(CommandRejection::AlreadyAgreed),
        None if pact.has_leader() || pact == Pact::Partition => {
            Nations::new(state, defs).could_agree(&Blocs::new(state), [a, b], pact)
        }
        None => Ok(()),
    }
}

pub(crate) fn can_propose(
    state: &State,
    defs: &Defs,
    country: CountryId,
    partner: CountryId,
    pact: Pact,
) -> Result<(), CommandRejection> {
    can_agree(state, defs, country, partner, pact)?;
    let same = |treaty: &Treaty| {
        matches!(treaty.phase, TreatyPhase::Proposed { .. })
            && treaty.terms == TreatyTerms::Pact(pact)
            && treaty.binds(country, partner)
    };
    if state.diplomacy.treaties.iter().any(same) {
        return Err(CommandRejection::AlreadyProposed);
    }
    Ok(())
}

/// The treaty must be waiting for this country's answer.
pub(crate) fn can_answer(
    state: &State,
    defs: &Defs,
    country: CountryId,
    treaty: TreatyId,
    accept: bool,
) -> Result<(), CommandRejection> {
    let Some(found) = state.diplomacy.treaties.get(treaty) else {
        return Err(CommandRejection::UnknownTreaty);
    };
    match (found.phase, found.terms) {
        (TreatyPhase::Proposed { .. }, TreatyTerms::Pact(pact))
            if found.countries[1] == country =>
        {
            if accept {
                can_agree(state, defs, found.countries[0], country, pact)?;
            }
            Ok(())
        }
        _ => Err(CommandRejection::UnknownTreaty),
    }
}

/// Either side may break a pact, but only the proposer takes back a proposal, and only the
/// winner gives up what a war brought. A truce binds both.
pub(crate) fn can_end(
    state: &State,
    country: CountryId,
    treaty: TreatyId,
) -> Result<(), CommandRejection> {
    let Some(found) = state.diplomacy.treaties.get(treaty) else {
        return Err(CommandRejection::UnknownTreaty);
    };
    let [first, second] = found.countries;
    match (found.phase, found.terms) {
        (TreatyPhase::Over, _) => Err(CommandRejection::UnknownTreaty),
        (TreatyPhase::InForce { .. }, TreatyTerms::Pact(_)) if country == second => Ok(()),
        (_, TreatyTerms::Truce) if [first, second].contains(&country) => {
            Err(CommandRejection::BoundByTreaty)
        }
        _ if country == first => Ok(()),
        _ => Err(CommandRejection::UnknownTreaty),
    }
}

pub(crate) fn propose(
    state: &mut State,
    defs: &Defs,
    country: CountryId,
    partner: CountryId,
    pact: Pact,
) {
    let until = state.days_elapsed + u64::from(defs.diplomacy.pacts.proposal_days);
    let treaty = state.diplomacy.treaties.push(Treaty {
        terms: TreatyTerms::Pact(pact),
        countries: [country, partner],
        phase: TreatyPhase::Proposed { until },
    });
    state.report(Interrupt::PactProposed(treaty));
}

pub(crate) fn answer(state: &mut State, defs: &Defs, treaty: TreatyId, accept: bool) {
    if !accept {
        refuse(state, defs, treaty);
        return;
    }
    let Treaty {
        terms,
        countries: [a, b],
        ..
    } = state.diplomacy.treaties[treaty];
    if let TreatyTerms::Pact(pact) = terms {
        state.diplomacy.refused.remove(&(a, b, pact));
        state.diplomacy.refused.remove(&(b, a, pact));
        if pact == Pact::Partition {
            let divided = Nations::new(state, defs).frontiers.divide([a, b]);
            let divided = divided.into_iter().map(|(node, to)| ((treaty, node), to));
            state.diplomacy.partitions.extend(divided);
        }
    }
    state.diplomacy.treaties[treaty].phase = TreatyPhase::InForce { until: None };
    state.report(Interrupt::PactSigned(treaty));
}

/// An offer comes to nothing, and whoever made it remembers how much it was worth to them.
fn refuse(state: &mut State, defs: &Defs, treaty: TreatyId) {
    let found = &state.diplomacy.treaties[treaty];
    if let (TreatyTerms::Pact(pact), [proposer, partner]) = (found.terms, found.countries) {
        let nations = Nations::new(state, defs);
        let wish = explain_wish(state, defs, &nations, [proposer, partner], pact, None);
        let refused = &mut state.diplomacy.refused;
        refused.insert((proposer, partner, pact), wish);
    }
    close(state, treaty);
}

/// A proposal comes to nothing, or a treaty is no longer in force.
fn close(state: &mut State, treaty: TreatyId) {
    let phase = &mut state.diplomacy.treaties[treaty].phase;
    let event = match std::mem::replace(phase, TreatyPhase::Over) {
        TreatyPhase::Proposed { .. } => Interrupt::PactRefused(treaty),
        TreatyPhase::InForce { .. } => Interrupt::TreatyEnded(treaty),
        TreatyPhase::Over => return,
    };
    state.report(event);
}

pub(crate) fn end(state: &mut State, defs: &Defs, treaty: TreatyId) {
    let Treaty {
        terms, countries, ..
    } = state.diplomacy.treaties[treaty];
    let broken = state.diplomacy.treaties[treaty].is_in_force();
    if let (true, TreatyTerms::Pact(_)) = (broken, terms) {
        remember(state, countries, defs.diplomacy.relations.pact_broken);
    }
    close(state, treaty);
}

/// Whoever claims a frontier that a partition leaves to the other breaks it.
pub(crate) fn break_partition(state: &mut State, defs: &Defs, country: CountryId, node: NodeId) {
    while let Some(treaty) = state.diplomacy.reserved_from(node, country) {
        end(state, defs, treaty);
    }
}

/// Proposals that nobody answered, and treaties whose time is up.
pub(super) fn expire(state: &mut State, defs: &Defs) {
    let today = state.days_elapsed;
    for treaty in state.diplomacy.treaties.ids() {
        match state.diplomacy.treaties[treaty].phase {
            TreatyPhase::Proposed { until } if until <= today => refuse(state, defs, treaty),
            TreatyPhase::InForce { until: Some(until) } if until <= today => close(state, treaty),
            _ => {}
        }
    }
    let Diplomacy {
        partitions,
        treaties,
        ..
    } = &mut state.diplomacy;
    partitions.retain(|(treaty, _), _| treaties[*treaty].is_in_force());
}

/// A part of the income tax of the last weekly settlement goes to those who won a war, as far as the
/// money is there.
pub(super) fn pay_reparations(state: &mut State, defs: &Defs) {
    let share = defs.diplomacy.peace.reparations_share;
    let in_force = state.diplomacy.in_force();
    let due: Vec<_> = in_force
        .filter(|(_, treaty)| treaty.terms == TreatyTerms::Reparations)
        .map(|(_, treaty)| {
            let [receiver, payer] = treaty.countries;
            let posted = &state.countries.ledger[payer].posted;
            (receiver, payer, posted[Posting::IncomeTax as usize] * share)
        })
        .collect();
    let posting = Posting::Reparations;
    for (receiver, payer, pounds) in due {
        let countries = &mut state.countries;
        let pounds = pounds.min(countries.treasury[payer].max(0.0));
        countries.post(payer, posting, Source::Country(receiver), -pounds);
        countries.post(receiver, posting, Source::Country(payer), pounds);
    }
}
