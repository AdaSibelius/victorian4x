//! From the first demand to the peace: plays, conferences, fronts, battles, and blockades.

mod deals;
mod fronts;
mod navy;
mod peace;
mod plays;
mod pressure;
mod reach;
mod score;
mod sides;
mod worth;

use defs::{CountryId, Defs, FormationId, WarId};

use crate::forces;
use crate::state::{State, WarPhase};
use crate::CommandRejection;

pub(crate) use deals::{
    accept as accept_deal, answer, call, can_accept as can_accept_deal, can_answer, can_call,
    can_offer as can_offer_deal, offer as offer_deal,
};
pub(crate) use fronts::{explain_advance, explain_attack, explain_defense};
pub(crate) use navy::{explain_blockade, explain_control, patrols, power_to_close};
pub(crate) use peace::{accept, can_accept, can_concede, can_offer, concede, offer};
pub(crate) use plays::{can_declare, can_start, declare, start};
pub(crate) use pressure::{
    demandable, demands_on, explain_demand_cost, explain_submission, explain_submission_in,
    explain_threat, explain_threat_in, payers, Standoff,
};
pub(crate) use reach::Reach;
pub(crate) use score::{
    explain as explain_score, explain_acceptance, explain_cost, explain_exhaustion, score_for,
    share_at,
};
pub(crate) use sides::{add, can_add, can_join, can_refuse, join, refuse};
pub(crate) use worth::{
    explain_agreement, explain_backing, explain_power_at, explain_power_of_side, explain_stake,
    Stakes,
};

/// Whoever wages no war skips all of this.
pub(crate) fn daily(state: &mut State, defs: &Defs) {
    plays::meet_deadlines(state, defs);
    let wars: Vec<WarId> = state.diplomacy.fought().collect();
    if wars.is_empty() {
        return;
    }
    fronts::refresh(state, defs);
    for war in &wars {
        navy::fight(state, defs, *war);
    }
    for front in state.diplomacy.fronts.ids() {
        if state.diplomacy.fronts[front].open {
            fronts::fight(state, defs, front);
        }
    }
    fronts::refresh(state, defs);
    navy::enforce_blockades(state, defs);
    for war in wars {
        navy::count_stopped_trade(state, defs, war);
        peace::dictate(state, defs, war);
    }
}

/// The side of a play or war that a country leads.
pub(crate) fn led_side(
    state: &State,
    country: CountryId,
    war: WarId,
) -> Result<usize, CommandRejection> {
    let found = state.diplomacy.wars.get(war);
    let found = found.filter(|war| war.phase != WarPhase::Over);
    let found = found.ok_or(CommandRejection::UnknownWar)?;
    let mut leaders = found.sides.iter().map(|side| side.leader());
    let led = leaders.position(|leader| leader == country);
    led.ok_or(CommandRejection::NotTheLeader)
}

/// Both sides of a battle lose strength by the `power` they face: `rate * enemy / (own + enemy)`.
/// In terms of power that is the same for both, so the side with fewer forces is hurt more. Whoever
/// is worn down gives up its mission.
fn clash(
    state: &mut State,
    defs: &Defs,
    war: WarId,
    sides: [Vec<FormationId>; 2],
    power: [f64; 2],
    rate: f64,
) {
    if power[0] <= 0.0 || power[1] <= 0.0 {
        return;
    }
    for (side, formations) in sides.iter().enumerate() {
        let lost = rate * power[1 - side] / (power[0] + power[1]);
        let members = &state.diplomacy.wars[war].sides[side].members;
        let all: f64 = members
            .iter()
            .map(|country| forces::national_power(state, defs, *country))
            .sum();
        for id in formations {
            let before = forces::explain_power(state, defs, *id, None);
            if before > 0.0 {
                state.diplomacy.wars[war].sides[side].losses += lost * before / all;
            }
            forces::lose_strength(state, defs, *id, lost);
        }
    }
}
