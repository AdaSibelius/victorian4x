//! How wars end, and what changes hands.

use defs::{CountryId, Defs, Demand, Demands, Interrupt, NodeId, WarId};

use super::plays::{can_demand, sign_truce};
use super::score::explain_acceptance;
use super::{fronts, led_side, navy, score};
use crate::government;
use crate::state::{State, Treaty, TreatyPhase, TreatyTerms, WarPhase};
use crate::CommandRejection;

pub(crate) fn can_offer(
    state: &State,
    defs: &Defs,
    country: CountryId,
    war: WarId,
    demands: &Demands,
) -> Result<(), CommandRejection> {
    let side = led_side(state, country, war)?;
    let war = &state.diplomacy.wars[war];
    if !matches!(war.phase, WarPhase::Fought { .. }) {
        return Err(CommandRejection::NotAtWar);
    }
    can_demand(state, defs, &war.sides[1 - side].members, demands)
}

pub(crate) fn offer(state: &mut State, side: usize, war: WarId, demands: Demands) {
    let side = &mut state.diplomacy.wars[war].sides[side];
    side.offer = Some(demands);
    let by = side.leader();
    state.report(Interrupt::PeaceOffered { war, by });
}

/// The other side must have made an offer.
pub(crate) fn can_accept(
    state: &State,
    country: CountryId,
    war: WarId,
) -> Result<(), CommandRejection> {
    let side = led_side(state, country, war)?;
    match state.diplomacy.wars[war].sides[1 - side].offer {
        Some(_) => Ok(()),
        None => Err(CommandRejection::NoOffer),
    }
}

pub(crate) fn accept(state: &mut State, defs: &Defs, side: usize, war: WarId) {
    let winner = 1 - side;
    if let Some(demands) = state.diplomacy.wars[war].sides[winner].offer {
        settle(state, defs, war, winner, demands);
    }
}

/// Those who made the demands can drop them only before the war.
pub(crate) fn can_concede(
    state: &State,
    country: CountryId,
    war: WarId,
) -> Result<(), CommandRejection> {
    let side = led_side(state, country, war)?;
    match state.diplomacy.wars[war].phase {
        WarPhase::Fought { .. } if side == 0 => Err(CommandRejection::AtWarAlready),
        _ => Ok(()),
    }
}

pub(crate) fn concede(state: &mut State, defs: &Defs, side: usize, war: WarId) {
    let demands = match side {
        0 => Demands::default(),
        _ => state.diplomacy.wars[war].demands,
    };
    settle(state, defs, war, 0, demands);
}

/// A side that has lost cannot refuse an offer that is worth no more than what it lost.
pub(super) fn dictate(state: &mut State, defs: &Defs, war: WarId) {
    for side in [0, 1] {
        let Some(demands) = state.diplomacy.wars[war].sides[side].offer else {
            continue;
        };
        let score = score::score_for(state, defs, war, side);
        let accepted = explain_acceptance(state, defs, war, 1 - side, &demands, None) >= 0.0;
        if score >= defs.diplomacy.peace.dictated_at && accepted {
            settle(state, defs, war, side, demands);
            return;
        }
    }
}

/// Occupied nodes return to their owners, except those that the leader of `winner` receives.
fn settle(state: &mut State, defs: &Defs, war: WarId, winner: usize, demands: Demands) {
    let sides = &state.diplomacy.wars[war].sides;
    let [gains, pays] = [winner, 1 - winner].map(|side| sides[side].leader());
    sign_truce(state, defs, war);
    let mut ceded = false;
    for demand in demands.iter() {
        match demand {
            Demand::Cession(node) => {
                cede(state, node, gains);
                ceded = true;
            }
            Demand::TreatyPort(node) => {
                if let Some(owner) = state.nodes.owner[node] {
                    let terms = TreatyTerms::TreatyPort(node);
                    grant(state, terms, [gains, owner], None);
                }
            }
            Demand::Reparations => {
                let days = u64::from(defs.diplomacy.peace.reparations_weeks) * 7;
                let until = Some(state.days_elapsed + days);
                grant(state, TreatyTerms::Reparations, [gains, pays], until);
            }
        }
    }
    let State {
        diplomacy, nodes, ..
    } = &mut *state;
    let over = &mut diplomacy.wars[war];
    over.phase = WarPhase::Over;
    diplomacy
        .occupied
        .retain(|node, _| nodes.owner[*node].is_none_or(|owner| over.side_of(owner).is_none()));
    fronts::refresh(state, defs);
    navy::enforce_blockades(state, defs);
    if ceded {
        government::count_politics(state, defs);
    }
    state.report(Interrupt::PeaceSigned(war));
}

fn grant(state: &mut State, terms: TreatyTerms, countries: [CountryId; 2], until: Option<u64>) {
    state.diplomacy.treaties.push(Treaty {
        terms,
        countries,
        phase: TreatyPhase::InForce { until },
    });
}

/// The node changes hands with everyone and everything in it. What the old owner ordered at its
/// yards is lost, and so are rights that others had there.
fn cede(state: &mut State, node: NodeId, to: CountryId) {
    state.nodes.owner[node] = Some(to);
    let port = TreatyTerms::TreatyPort(node);
    let treaties = state.diplomacy.treaties.iter_mut();
    for treaty in treaties.filter(|treaty| treaty.terms == port) {
        treaty.phase = TreatyPhase::Over;
    }
    let buildings = &state.buildings;
    let yards = &mut state.forces.yards;
    yards.retain(|yard, _| buildings.node[*yard] != node);
}
