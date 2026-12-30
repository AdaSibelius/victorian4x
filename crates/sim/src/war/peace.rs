//! How wars end, and what changes hands.

use defs::{Bargain, CountryId, Defs, Demand, Demands, Interrupt, NodeId, WarId};

use super::plays::{can_demand, sign_truce};
use super::score::explain_acceptance;
use super::{deals, fronts, led_side, navy, score, sides};
use crate::diplomacy::is_in_default;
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
    let by = |demand| war.sides[side].claimant(demand);
    can_demand(state, defs, by, &war.sides[1 - side].members, demands)
}

pub(crate) fn offer(state: &mut State, side: usize, war: WarId, demands: Demands) {
    let side = &mut state.diplomacy.wars[war].sides[side];
    side.offer = Some(Bargain {
        asks: demands,
        grants: Demands::default(),
    });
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
    let war = &state.diplomacy.wars[war];
    match (war.phase, war.sides[1 - side].offer) {
        (WarPhase::Fought { .. }, Some(_)) => Ok(()),
        (WarPhase::Fought { .. }, None) => Err(CommandRejection::NoOffer),
        _ => Err(CommandRejection::NotAtWar),
    }
}

pub(crate) fn accept(state: &mut State, defs: &Defs, side: usize, war: WarId) {
    let by = 1 - side;
    if let Some(offer) = state.diplomacy.wars[war].sides[by].offer {
        settle(state, defs, war, offer.gains(by), &[]);
    }
}

/// In a war a side can give in only to demands that were made of it.
pub(crate) fn can_concede(
    state: &State,
    country: CountryId,
    war: WarId,
) -> Result<(), CommandRejection> {
    let side = led_side(state, country, war)?;
    let conflict = &state.diplomacy.wars[war];
    match conflict.phase {
        WarPhase::Fought { .. } if conflict.sides[1 - side].claims.is_empty() => {
            Err(CommandRejection::AtWarAlready)
        }
        WarPhase::Fought { .. } => Ok(()),
        _ => sides::before_war(state, war).map(|_| ()),
    }
}

/// The other side gets everything it demanded, and this one nothing. Before the war, members of the
/// side are asked before they lose anything.
pub(crate) fn concede(state: &mut State, defs: &Defs, side: usize, war: WarId) {
    let conflict = &state.diplomacy.wars[war];
    let mut gains = [Demands::default(); 2];
    gains[1 - side] = conflict.sides[1 - side].demands();
    if matches!(conflict.phase, WarPhase::Fought { .. }) {
        settle(state, defs, war, gains, &[]);
    } else {
        deals::sign(state, defs, war, gains);
    }
}

/// A side that has lost cannot refuse an offer that is worth no more than what it lost.
pub(super) fn dictate(state: &mut State, defs: &Defs, war: WarId) {
    for side in [0, 1] {
        let Some(offer) = state.diplomacy.wars[war].sides[side].offer else {
            continue;
        };
        let score = score::score_for(state, defs, war, side);
        let accepted = explain_acceptance(state, defs, war, 1 - side, &offer.asks, None) >= 0.0;
        if score >= defs.diplomacy.peace.dictated_at && accepted {
            settle(state, defs, war, offer.gains(side), &[]);
            return;
        }
    }
}

/// Who would have to give what the side that they are on is asked for.
pub(super) fn payer(state: &State, war: WarId, side: usize, demand: Demand) -> CountryId {
    let sides = &state.diplomacy.wars[war].sides;
    let leader = sides[side].leader();
    match demand {
        Demand::Cession(node) | Demand::TreatyPort(node) => {
            state.nodes.owner[node].unwrap_or(leader)
        }
        Demand::DebtService => {
            let lender = sides[1 - side].claimant(demand);
            let mut members = sides[side].members.iter().copied();
            let debtor = members.find(|member| is_in_default(state, *member, lender));
            debtor.unwrap_or(leader)
        }
        Demand::Reparations => leader,
    }
}

/// Each side `gains` something, and whoever demanded it receives it. Occupied nodes that nobody
/// receives return to their owners. There is no truce with those who are `left` out of the peace.
pub(super) fn settle(
    state: &mut State,
    defs: &Defs,
    war: WarId,
    gains: [Demands; 2],
    left: &[CountryId],
) {
    sign_truce(state, defs, war, left);
    let mut ceded = false;
    for (side, demands) in gains.iter().enumerate() {
        for demand in demands.iter() {
            let to = state.diplomacy.wars[war].sides[side].claimant(demand);
            let from = payer(state, war, 1 - side, demand);
            match demand {
                Demand::Cession(node) => {
                    cede(state, node, to);
                    ceded = true;
                }
                Demand::TreatyPort(node) => {
                    grant(state, TreatyTerms::TreatyPort(node), [to, from], None);
                }
                Demand::DebtService => grant(state, TreatyTerms::DebtService, [to, from], None),
                Demand::Reparations => {
                    let days = u64::from(defs.diplomacy.peace.reparations_weeks) * 7;
                    let until = Some(state.days_elapsed + days);
                    grant(state, TreatyTerms::Reparations, [to, from], until);
                }
            }
        }
    }
    let State {
        diplomacy, nodes, ..
    } = &mut *state;
    let over = &mut diplomacy.wars[war];
    over.phase = WarPhase::Over;
    over.deal = None;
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
