//! What commands about treaties, plays, and peace require and do.

use defs::{CountryId, Defs, WarId, WorldCommand};

use super::{known_country, CommandRejection};
use crate::state::State;
use crate::{diplomacy, war};

/// The country that gives the command is known. No other commands get here.
pub(super) fn check(
    state: &State,
    defs: &Defs,
    command: WorldCommand,
) -> Result<(), CommandRejection> {
    match command {
        WorldCommand::ProposePact {
            country,
            partner,
            pact,
        } => {
            known_country(defs, partner)?;
            diplomacy::can_propose(state, defs, country, partner, pact)
        }
        WorldCommand::AnswerPact {
            country,
            treaty,
            accept,
        } => diplomacy::can_answer(state, defs, country, treaty, accept),
        WorldCommand::EndTreaty { country, treaty } => diplomacy::can_end(state, country, treaty),
        WorldCommand::StartPlay {
            country,
            target,
            demands,
        } => {
            known_country(defs, target)?;
            war::can_start(state, defs, country, target, &demands)
        }
        WorldCommand::DeclareWar { country, war } => war::can_declare(state, country, war),
        WorldCommand::Concede { country, war } => war::can_concede(state, country, war),
        WorldCommand::OfferPeace {
            country,
            war,
            demands,
        } => war::can_offer(state, defs, country, war, &demands),
        WorldCommand::AcceptPeace { country, war } => war::can_accept(state, country, war),
        WorldCommand::JoinSide {
            country,
            war,
            with,
            demand,
        } => war::can_join(state, defs, country, war, with, demand),
        WorldCommand::RefuseCall { country, war } => war::can_refuse(state, country, war),
        WorldCommand::AddDemand {
            country,
            war,
            demand,
        } => war::can_add(state, defs, country, war, demand),
        WorldCommand::CallConference { country, war } => war::can_call(state, country, war),
        WorldCommand::OfferDeal {
            country,
            war,
            bargain,
        } => war::can_offer_deal(state, country, war, &bargain),
        WorldCommand::AcceptDeal { country, war } => war::can_accept_deal(state, country, war),
        WorldCommand::AnswerDeal { country, war, .. } => war::can_answer(state, country, war),
        other => unreachable!("{other:?} is no diplomacy"),
    }
}

/// `command` has just passed [`check`].
pub(super) fn apply(state: &mut State, defs: &Defs, command: WorldCommand) {
    match command {
        WorldCommand::ProposePact {
            country,
            partner,
            pact,
        } => diplomacy::propose(state, defs, country, partner, pact),
        WorldCommand::AnswerPact { treaty, accept, .. } => {
            diplomacy::answer(state, defs, treaty, accept);
        }
        WorldCommand::EndTreaty { treaty, .. } => diplomacy::end(state, defs, treaty),
        WorldCommand::StartPlay {
            country,
            target,
            demands,
        } => war::start(state, defs, country, target, demands),
        WorldCommand::DeclareWar { war, .. } => war::declare(state, defs, war),
        WorldCommand::Concede { country, war } => {
            war::concede(state, defs, side(state, country, war), war);
        }
        WorldCommand::OfferPeace {
            country,
            war,
            demands,
        } => war::offer(state, side(state, country, war), war, demands),
        WorldCommand::AcceptPeace { country, war } => {
            war::accept(state, defs, side(state, country, war), war);
        }
        WorldCommand::JoinSide {
            country,
            war,
            with,
            demand,
        } => war::join(state, defs, country, war, with, demand),
        WorldCommand::RefuseCall { country, war } => war::refuse(state, defs, country, war),
        WorldCommand::AddDemand {
            country,
            war,
            demand,
        } => war::add(state, defs, country, war, demand),
        WorldCommand::CallConference { country, war } => war::call(state, defs, country, war),
        WorldCommand::OfferDeal {
            country,
            war,
            bargain,
        } => war::offer_deal(state, side(state, country, war), war, bargain),
        WorldCommand::AcceptDeal { country, war } => {
            war::accept_deal(state, defs, side(state, country, war), war);
        }
        WorldCommand::AnswerDeal {
            country,
            war,
            agree,
        } => war::answer(state, defs, country, war, agree),
        other => unreachable!("{other:?} is no diplomacy"),
    }
}

fn side(state: &State, country: CountryId, war: WarId) -> usize {
    war::led_side(state, country, war).expect("I2: the command was checked for its leader")
}
