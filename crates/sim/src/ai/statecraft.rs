//! Treaties: what a country signs and offers.

use defs::{CountryId, Defs, Pact, TreatyId, TreatyPhase, TreatyTerms, WorldCommand};

use super::{demands, order};
use crate::diplomacy::{explain_acceptance, explain_wish, Blocs, Nations};
use crate::state::State;
use crate::war::Reach;

/// `reach` is that of all forces this month, and `nations` how the countries compare.
pub(super) fn negotiate(
    state: &mut State,
    defs: &Defs,
    reach: &Reach,
    nations: &Nations,
    country: CountryId,
) {
    answer(state, defs, nations, country);
    match state.diplomacy.role_of(country) {
        Some(role) => demands::reconsider(state, defs, reach, country, role.war),
        None => demands::demand(state, defs, reach, country),
    }
    propose(state, defs, nations, country);
}

/// Sign what is worth signing, the best first since a country has one protector at most and joins
/// one customs union, and turn down the rest.
fn answer(state: &mut State, defs: &Defs, nations: &Nations, country: CountryId) {
    let mut waiting: Vec<(f64, TreatyId)> = {
        let treaties = state.diplomacy.treaties.ids();
        let to_us = treaties.filter_map(|id| {
            let treaty = state.diplomacy.treaties[id];
            match (treaty.terms, treaty.phase, treaty.countries) {
                (TreatyTerms::Pact(pact), TreatyPhase::Proposed { .. }, [other, us])
                    if us == country =>
                {
                    let sides = [other, country];
                    Some((
                        explain_acceptance(state, defs, nations, sides, pact, None),
                        id,
                    ))
                }
                _ => None,
            }
        });
        to_us.collect()
    };
    waiting.sort_by(|(a, _), (b, _)| b.total_cmp(a));
    for (worth, treaty) in waiting {
        let answer = |accept| WorldCommand::AnswerPact {
            country,
            treaty,
            accept,
        };
        if !(worth >= 0.0 && order(state, defs, answer(true))) {
            order(state, defs, answer(false));
        }
    }
}

/// From time to time, offer everyone the first pact that both sides want and may sign. Countries
/// take turns, so that they do not all ask on the same day.
fn propose(state: &mut State, defs: &Defs, nations: &Nations, country: CountryId) {
    let turn = i64::from(state.date.months()) + i64::from(country.0);
    if turn % i64::from(defs.ai.statecraft.proposal_months) != 0 {
        return;
    }
    for partner in defs.scenario.countries.ids().filter(|id| *id != country) {
        let sides = [country, partner];
        let wanted = |state: &State, pact: &Pact| {
            nations
                .could_agree(&Blocs::new(state), sides, *pact)
                .is_ok()
                && explain_acceptance(state, defs, nations, sides, *pact, None) >= 0.0
                && explain_wish(state, defs, nations, sides, *pact, None) >= 0.0
        };
        let new =
            |state: &State, pact: &Pact| state.diplomacy.pact(country, partner, *pact).is_none();
        let pact = Pact::ALL.into_iter().find(|p| {
            new(state, p) && wanted(state, p) && worth_asking(state, defs, nations, sides, *p)
        });
        if let Some(pact) = pact {
            let offer = WorldCommand::ProposePact {
                country,
                partner,
                pact,
            };
            order(state, defs, offer);
        }
    }
}

/// Whether the first country never offered the second this pact in vain, or has come to want it
/// clearly more since.
fn worth_asking(
    state: &State,
    defs: &Defs,
    nations: &Nations,
    sides: [CountryId; 2],
    pact: Pact,
) -> bool {
    let [country, partner] = sides;
    let refused = state.diplomacy.refused.get(&(country, partner, pact));
    refused.is_none_or(|then| {
        let now = explain_wish(state, defs, nations, sides, pact, None);
        now >= then + defs.ai.statecraft.repeat_offer_at
    })
}
