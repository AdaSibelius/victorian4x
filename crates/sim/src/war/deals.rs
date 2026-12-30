//! Conferences, where the leaders of both sides trade demands to avoid a war.

use std::collections::BTreeSet;

use defs::{Bargain, CountryId, Defs, Demand, Demands, Interrupt, WarId, WarPhase};

use super::peace::{payer, settle};
use super::sides::before_war;
use super::{led_side, plays};
use crate::diplomacy::remember;
use crate::state::{Deal, State};
use crate::CommandRejection;

pub(crate) fn can_call(
    state: &State,
    country: CountryId,
    war: WarId,
) -> Result<(), CommandRejection> {
    led_side(state, country, war)?;
    match before_war(state, war)?.phase {
        WarPhase::Conference { .. } => Err(CommandRejection::HadConference),
        _ => Ok(()),
    }
}

/// The war cannot begin before the leaders had some time to talk.
pub(crate) fn call(state: &mut State, defs: &Defs, country: CountryId, war: WarId) {
    let days = u64::from(defs.diplomacy.crises.conference_days);
    let conflict = &mut state.diplomacy.wars[war];
    if let Some(war_on) = conflict.phase.war_on() {
        let war_on = war_on.max(state.days_elapsed + days);
        conflict.phase = WarPhase::Conference { war_on };
        state.report(Interrupt::ConferenceCalled { war, by: country });
    }
}

fn at_conference(state: &State, war: WarId) -> Result<(), CommandRejection> {
    match before_war(state, war)?.phase {
        WarPhase::Conference { .. } => Ok(()),
        _ => Err(CommandRejection::NoConference),
    }
}

/// Only what one side demanded of the other can be a part of a deal.
pub(crate) fn can_offer(
    state: &State,
    country: CountryId,
    war: WarId,
    bargain: &Bargain,
) -> Result<(), CommandRejection> {
    let side = led_side(state, country, war)?;
    at_conference(state, war)?;
    let sides = &state.diplomacy.wars[war].sides;
    let demanded = |by: usize, demands: &Demands| {
        let all = sides[by].demands();
        demands.iter().all(|demand| all.contains(demand))
    };
    if demanded(side, &bargain.asks) && demanded(1 - side, &bargain.grants) {
        Ok(())
    } else {
        Err(CommandRejection::NotDemanded)
    }
}

pub(crate) fn offer(state: &mut State, side: usize, war: WarId, bargain: Bargain) {
    let side = &mut state.diplomacy.wars[war].sides[side];
    side.offer = Some(bargain);
    let by = side.leader();
    state.report(Interrupt::DealOffered { war, by });
}

pub(crate) fn can_accept(
    state: &State,
    country: CountryId,
    war: WarId,
) -> Result<(), CommandRejection> {
    let side = led_side(state, country, war)?;
    at_conference(state, war)?;
    let offer = state.diplomacy.wars[war].sides[1 - side].offer;
    offer.map(|_| ()).ok_or(CommandRejection::NoOffer)
}

pub(crate) fn accept(state: &mut State, defs: &Defs, side: usize, war: WarId) {
    if let Some(offer) = state.diplomacy.wars[war].sides[1 - side].offer {
        sign(state, defs, war, offer.gains(1 - side));
    }
}

/// The leaders have agreed. Whoever else would have to give something up is asked first.
pub(super) fn sign(state: &mut State, defs: &Defs, war: WarId, gains: [Demands; 2]) {
    let mut waiting = BTreeSet::new();
    for (side, demands) in gains.iter().enumerate() {
        let leader = state.diplomacy.wars[war].sides[1 - side].leader();
        let payers = demands
            .iter()
            .map(|demand| payer(state, war, 1 - side, demand));
        waiting.extend(payers.filter(|payer| *payer != leader));
    }
    let asked = !waiting.is_empty();
    state.diplomacy.wars[war].deal = Some(Deal {
        gains,
        until: state.days_elapsed + u64::from(defs.diplomacy.crises.deal_days),
        waiting,
        refused: BTreeSet::new(),
    });
    if asked {
        state.report(Interrupt::DealSigned(war));
    } else {
        conclude(state, defs, war);
    }
}

pub(crate) fn can_answer(
    state: &State,
    country: CountryId,
    war: WarId,
) -> Result<(), CommandRejection> {
    let conflict = state.diplomacy.wars.get(war);
    let deal = conflict.and_then(|war| war.deal.as_ref());
    match deal.filter(|deal| deal.waiting.contains(&country)) {
        Some(_) => Ok(()),
        None => Err(CommandRejection::NotAsked),
    }
}

pub(crate) fn answer(state: &mut State, defs: &Defs, country: CountryId, war: WarId, agree: bool) {
    let Some(deal) = &mut state.diplomacy.wars[war].deal else {
        return;
    };
    deal.waiting.remove(&country);
    if !agree {
        deal.refused.insert(country);
    }
    let done = deal.waiting.is_empty();
    if !agree {
        state.report(Interrupt::DealRefused { war, by: country });
    }
    if done {
        conclude(state, defs, war);
    }
}

/// Whoever did not answer in time has refused.
pub(super) fn expire(state: &mut State, defs: &Defs, war: WarId) {
    let deal = state.diplomacy.wars[war].deal.as_ref();
    for country in deal.map_or_else(BTreeSet::new, |deal| deal.waiting.clone()) {
        answer(state, defs, country, war, false);
    }
}

/// Everyone who agreed has peace. The others face alone what they did not give up.
fn conclude(state: &mut State, defs: &Defs, war: WarId) {
    let Some(deal) = state.diplomacy.wars[war].deal.take() else {
        return;
    };
    let mut alone: Vec<([CountryId; 2], Vec<Demand>)> = Vec::new();
    let mut agreed = [Vec::new(), Vec::new()];
    for (side, demands) in deal.gains.iter().enumerate() {
        for demand in demands.iter() {
            let from = payer(state, war, 1 - side, demand);
            if !deal.refused.contains(&from) {
                agreed[side].push(demand);
                continue;
            }
            let by = state.diplomacy.wars[war].sides[side].claimant(demand);
            match alone.iter_mut().find(|(pair, _)| *pair == [by, from]) {
                Some((_, demands)) => demands.push(demand),
                None => alone.push(([by, from], vec![demand])),
            }
        }
    }
    let left_out = left_out(state, war, &deal);
    let refused: Vec<CountryId> = deal.refused.into_iter().collect();
    let gains = agreed.map(|demands| Demands::new(&demands).expect("I2: no more than demanded"));
    settle(state, defs, war, gains, &refused);
    for pair in left_out {
        remember(state, pair, defs.diplomacy.crises.left_out);
    }
    for ([by, from], demands) in alone {
        let demands = Demands::new(&demands).expect("I2: no more than demanded");
        if plays::can_start(state, defs, by, from, &demands).is_ok() {
            plays::open(state, defs, [by, from], &demands);
        }
    }
}

/// Every leader, and each member who demanded something and gets nothing.
fn left_out(state: &State, war: WarId, deal: &Deal) -> Vec<[CountryId; 2]> {
    let sides = state.diplomacy.wars[war].sides.iter().zip(&deal.gains);
    let pairs = sides.flat_map(|(side, gains)| {
        let with_claims = side.members.iter().skip(1).filter(|member| {
            let mut claims = side.claims.iter().filter(|claim| claim.by == **member);
            let first = claims.next();
            first.is_some_and(|claim| {
                !gains.contains(claim.demand) && !claims.any(|claim| gains.contains(claim.demand))
            })
        });
        with_claims.map(|member| [side.leader(), *member])
    });
    pairs.collect()
}
