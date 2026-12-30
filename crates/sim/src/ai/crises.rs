//! Conflicts that may still end without a war: who joins them, and what their leaders agree on.

use defs::{Bargain, CountryId, Defs, Demands, WarId, WarPhase, WorldCommand};

use super::demands::{self, Surroundings};
use super::{is_played, order};
use crate::diplomacy::{explain_relations, Standing};
use crate::state::State;
use crate::war::{self, Reach, Stakes};

pub(super) fn react(state: &mut State, defs: &Defs) {
    let plays: Vec<WarId> = state.diplomacy.plays().collect();
    if plays.is_empty() || !defs.ai.enabled {
        return;
    }
    let reach = Reach::new(state, defs);
    let powers = Standing::new(state, defs).great_powers(defs);
    for war in plays {
        for country in outsiders(state, &powers, war) {
            if !is_played(defs, country) {
                take_side(state, defs, &reach, country, war);
            }
        }
        answer(state, defs, &reach, war);
        for side in [0, 1] {
            let leader = state.diplomacy.wars[war].sides[side].leader();
            if !is_played(defs, leader) {
                strike_back(state, defs, &reach, war, side);
                talk(state, defs, &reach, war, side);
            }
        }
    }
}

/// Those who were called for help, and then the great powers that are free to join.
fn outsiders(state: &State, powers: &[CountryId], war: WarId) -> Vec<CountryId> {
    let sides = &state.diplomacy.wars[war].sides;
    let called = sides.iter().flat_map(|side| side.called.iter().copied());
    let mut found: Vec<CountryId> = called.collect();
    found.extend(powers);
    let mut seen = Vec::new();
    found.retain(|country| {
        let new = !seen.contains(country) && state.diplomacy.role_of(*country).is_none();
        seen.push(*country);
        new
    });
    found
}

/// Join the side that is more worth backing, if any is worth it. Whoever dislikes the other leader
/// also makes a demand of its own.
fn take_side(state: &mut State, defs: &Defs, reach: &Reach, country: CountryId, war: WarId) {
    let mut sides = [0, 1].map(|side| {
        let backing = war::explain_backing(state, defs, reach, country, (war, side), None);
        (backing, side)
    });
    sides.sort_by(|(a, _), (b, _)| b.total_cmp(a));
    for (_, side) in sides.into_iter().filter(|(backing, _)| *backing >= 0.0) {
        let leaders = [side, 1 - side].map(|at| state.diplomacy.wars[war].sides[at].leader());
        let hostile = explain_relations(state, defs, country, leaders[1], None) < 0.0;
        let around = hostile.then(|| Surroundings::new(state, defs, country));
        let aims = around.and_then(|around| demands::aims(state, defs, &around, leaders[1]));
        let aims: Vec<_> = aims.iter().flat_map(Demands::iter).map(Some).collect();
        for demand in aims.into_iter().chain([None]) {
            let join = WorldCommand::JoinSide {
                country,
                war,
                with: leaders[0],
                demand,
            };
            if order(state, defs, join) {
                return;
            }
        }
    }
    order(state, defs, WorldCommand::RefuseCall { country, war });
}

/// Members of either side give up what their leaders signed away, or do not.
fn answer(state: &mut State, defs: &Defs, reach: &Reach, war: WarId) {
    let deal = state.diplomacy.wars[war].deal.as_ref();
    let waiting: Vec<CountryId> = deal.iter().flat_map(|deal| deal.waiting.clone()).collect();
    for country in waiting.into_iter().filter(|id| !is_played(defs, *id)) {
        let agree = war::explain_agreement(state, defs, reach, war, country, None) >= 0.0;
        let answer = WorldCommand::AnswerDeal {
            country,
            war,
            agree,
        };
        order(state, defs, answer);
    }
}

/// A side that has made no demands makes one if it is the stronger.
fn strike_back(state: &mut State, defs: &Defs, reach: &Reach, war: WarId, side: usize) {
    let sides = &state.diplomacy.wars[war].sides;
    if !sides[side].claims.is_empty() {
        return;
    }
    let [ours, theirs] = [side, 1 - side]
        .map(|side| war::explain_power_of_side(state, defs, reach, war, side, None));
    let [country, target] = [side, 1 - side].map(|side| sides[side].leader());
    if ours <= theirs {
        return;
    }
    let around = Surroundings::new(state, defs, country);
    let aims = demands::aims(state, defs, &around, target);
    if let Some(demand) = aims.and_then(|aims| aims.iter().next()) {
        let add = WorldCommand::AddDemand {
            country,
            war,
            demand,
        };
        order(state, defs, add);
    }
}

/// Once others had time to join, invite the other leader if there is a deal that both would sign.
/// At the conference, sign what is worth it, or else offer the best of these deals.
fn talk(state: &mut State, defs: &Defs, reach: &Reach, war: WarId, side: usize) {
    let conflict = &state.diplomacy.wars[war];
    if conflict.deal.is_some() {
        return;
    }
    let country = conflict.sides[side].leader();
    let stakes = Stakes::new(state, defs, reach, war);
    match conflict.phase {
        WarPhase::Play { war_on } => {
            let left = u64::from(defs.diplomacy.plays.days);
            let since = (state.days_elapsed + left).saturating_sub(war_on);
            let ready = since >= u64::from(defs.ai.crises.talks_after_days);
            if ready && stakes.best_deal(side).is_some() {
                order(state, defs, WorldCommand::CallConference { country, war });
            }
        }
        WarPhase::Conference { .. } => {
            let theirs = conflict.sides[1 - side].offer;
            let worth = theirs.map(|offer| stakes.explain(side, &offer.gains(1 - side), None));
            if worth.is_some_and(|worth| worth >= 0.0) {
                order(state, defs, WorldCommand::AcceptDeal { country, war });
                return;
            }
            let Some(gains) = stakes.best_deal(side) else {
                return;
            };
            let bargain = Bargain {
                asks: gains[side],
                grants: gains[1 - side],
            };
            if conflict.sides[side].offer != Some(bargain) {
                let offer = WorldCommand::OfferDeal {
                    country,
                    war,
                    bargain,
                };
                order(state, defs, offer);
            }
        }
        WarPhase::Fought { .. } | WarPhase::Over => {}
    }
}
