//! How treaties come about, end, and change what countries charge each other.

use defs::{Cause, CountryId, Defs, GoodId, Interrupt, Pact, Posting, Term, TreatyId};

use super::relations::{explain_acceptance, remember};
use crate::explain::Sum;
use crate::state::{Goods, Source, State, Treaty, TreatyPhase, TreatyTerms};
use crate::CommandRejection;

/// Whether two countries could sign a pact today.
pub(crate) fn can_agree(
    state: &State,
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
        None => Ok(()),
    }
}

pub(crate) fn can_propose(
    state: &State,
    country: CountryId,
    partner: CountryId,
    pact: Pact,
) -> Result<(), CommandRejection> {
    can_agree(state, country, partner, pact)?;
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
                can_agree(state, found.countries[0], country, pact)?;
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
    }
    state.diplomacy.treaties[treaty].phase = TreatyPhase::InForce { until: None };
    state.report(Interrupt::PactSigned(treaty));
}

/// An offer comes to nothing, and whoever made it remembers how much it was worth to them.
fn refuse(state: &mut State, defs: &Defs, treaty: TreatyId) {
    let found = &state.diplomacy.treaties[treaty];
    if let (TreatyTerms::Pact(pact), [proposer, partner]) = (found.terms, found.countries) {
        let wish = explain_acceptance(state, defs, [partner, proposer], pact, None);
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
}

/// Share of the price that `importer` charges on a good from `partner`, after what a trade pact
/// takes off.
pub(crate) fn explain_tariff_rate(
    state: &State,
    defs: &Defs,
    [importer, partner]: [CountryId; 2],
    good: GoodId,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let rate = state.countries.tariffs[importer][partner][good];
    let treaty = state.diplomacy.pact(importer, partner, Pact::Trade);
    explain_after_pact(defs, rate, treaty, out)
}

/// What is left of a tariff `rate` under a trade pact, if there is one.
pub(crate) fn explain_after_pact(
    defs: &Defs,
    rate: f64,
    treaty: Option<TreatyId>,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    let mut sum = Sum::new(out);
    sum.add(Cause::AsSet, rate);
    if let Some(treaty) = treaty {
        sum.scale(Cause::Treaty(treaty), 1.0 - defs.diplomacy.pacts.tariff_cut);
    }
    sum.total()
}

/// [`explain_tariff_rate`] of every good.
pub(super) fn tariff_rates(
    state: &State,
    defs: &Defs,
    [importer, partner]: [CountryId; 2],
) -> Goods {
    let treaty = state.diplomacy.pact(importer, partner, Pact::Trade);
    let tariffs = state.countries.tariffs[importer][partner].iter();
    tariffs
        .map(|rate| explain_after_pact(defs, *rate, treaty, None))
        .collect()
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
