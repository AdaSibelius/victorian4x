//! Who takes part in a conflict before it comes to war, and what each of them demands.

use defs::{Claim, CountryId, Defs, Demand, Demands, Interrupt, Pact, WarId};

use super::plays::{bound, can_demand, differ};
use crate::diplomacy::{self, is_great_power, remember};
use crate::state::{State, War};
use crate::CommandRejection;

/// A conflict that can still be avoided, and about which the leaders have not signed anything.
pub(super) fn before_war(state: &State, war: WarId) -> Result<&War, CommandRejection> {
    let conflict = state.diplomacy.wars.get(war);
    let conflict = conflict.ok_or(CommandRejection::UnknownWar)?;
    if conflict.phase == defs::WarPhase::Over {
        return Err(CommandRejection::UnknownWar);
    }
    if conflict.phase.war_on().is_none() {
        return Err(CommandRejection::AtWarAlready);
    }
    if conflict.deal.is_some() {
        return Err(CommandRejection::DealSigned);
    }
    Ok(conflict)
}

pub(super) fn call(state: &mut State, war: WarId, side: usize, ally: CountryId) {
    state.diplomacy.wars[war].sides[side].called.insert(ally);
    state.report(Interrupt::CalledToArms { war, ally });
}

pub(crate) fn can_join(
    state: &State,
    defs: &Defs,
    country: CountryId,
    war: WarId,
    with: CountryId,
    demand: Option<Demand>,
) -> Result<(), CommandRejection> {
    let conflict = before_war(state, war)?;
    let side = conflict.side_of(with).ok_or(CommandRejection::NotTheirs)?;
    if state.diplomacy.role_of(country).is_some() {
        return Err(CommandRejection::AlreadyEngaged);
    }
    if !conflict.sides[side].called.contains(&country) && !is_great_power(state, defs, country) {
        return Err(CommandRejection::NoGreatPower);
    }
    let mut enemies = conflict.sides[1 - side].members.iter();
    if enemies.any(|enemy| bound(state, country, *enemy)) {
        return Err(CommandRejection::BoundByTreaty);
    }
    demand.map_or(Ok(()), |demand| {
        has_room(state, defs, country, conflict, side, demand)
    })
}

/// Whether a side can demand one thing more, for one of its members or whoever joins it.
fn has_room(
    state: &State,
    defs: &Defs,
    by: CountryId,
    conflict: &War,
    side: usize,
    demand: Demand,
) -> Result<(), CommandRejection> {
    let claims = conflict.sides[side].claims.iter().map(|claim| claim.demand);
    let all: Vec<Demand> = claims.chain([demand]).collect();
    let all = Demands::new(&all).ok_or(CommandRejection::NoRoom)?;
    differ(&all)?;
    let new = Demands::new(&[demand]).ok_or(CommandRejection::NoRoom)?;
    can_demand(state, defs, |_| by, &conflict.sides[1 - side].members, &new)
}

/// Whoever joins one side leaves the other one alone, even if both called.
pub(crate) fn join(
    state: &mut State,
    defs: &Defs,
    country: CountryId,
    war: WarId,
    with: CountryId,
    demand: Option<Demand>,
) {
    let Some(side) = state.diplomacy.wars[war].side_of(with) else {
        return;
    };
    let ours = &mut state.diplomacy.wars[war].sides[side];
    ours.called.remove(&country);
    ours.members.push(country);
    if state.diplomacy.wars[war].sides[1 - side]
        .called
        .contains(&country)
    {
        refuse(state, defs, country, war);
    }
    state.report(Interrupt::SideJoined { war, by: country });
    if let Some(demand) = demand {
        add(state, defs, country, war, demand);
    }
}

pub(crate) fn can_refuse(
    state: &State,
    country: CountryId,
    war: WarId,
) -> Result<(), CommandRejection> {
    let mut sides = before_war(state, war)?.sides.iter();
    if sides.any(|side| side.called.contains(&country)) {
        Ok(())
    } else {
        Err(CommandRejection::NotCalled)
    }
}

/// The pacts that promised help to the leader who called end, which costs relations.
pub(crate) fn refuse(state: &mut State, defs: &Defs, country: CountryId, war: WarId) {
    for side in [0, 1] {
        let caller = &mut state.diplomacy.wars[war].sides[side];
        let leader = caller.leader();
        if !caller.called.remove(&country) {
            continue;
        }
        for pact in [Pact::Alliance, Pact::Defense, Pact::Protection] {
            if let Some(treaty) = state.diplomacy.pact(leader, country, pact) {
                diplomacy::end(state, defs, treaty);
            }
        }
        state.report(Interrupt::CallRefused { war, by: country });
    }
}

pub(crate) fn can_add(
    state: &State,
    defs: &Defs,
    country: CountryId,
    war: WarId,
    demand: Demand,
) -> Result<(), CommandRejection> {
    let conflict = before_war(state, war)?;
    let side = conflict.side_of(country);
    let side = side.ok_or(CommandRejection::UnknownWar)?;
    let ours = &conflict.sides[side];
    if ours.leader() != country && ours.claims.iter().any(|claim| claim.by == country) {
        return Err(CommandRejection::NoRoom);
    }
    has_room(state, defs, country, conflict, side, demand)
}

pub(crate) fn add(state: &mut State, defs: &Defs, by: CountryId, war: WarId, demand: Demand) {
    let conflict = &mut state.diplomacy.wars[war];
    let Some(side) = conflict.side_of(by) else {
        return;
    };
    conflict.sides[side].claims.push(Claim { by, demand });
    let other = conflict.sides[1 - side].leader();
    remember(state, [by, other], defs.diplomacy.relations.demands_made);
    state.report(Interrupt::DemandAdded { war, by });
}
