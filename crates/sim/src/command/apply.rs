//! What each world command does.

use defs::{Defs, Rate, ResearchShares, Work, WorldCommand};

use super::{budget, check, diplomacy, method_to_build, share};
use crate::government::{self, enact, tariff_limits};
use crate::state::State;
use crate::{economy, forces};

/// `command` has passed [`super::check`].
pub(crate) fn apply(state: &mut State, defs: &Defs, command: WorldCommand) {
    match command {
        WorldCommand::SetResearch { country, tech } => {
            let branch = defs.techs[tech].branch;
            state.countries.research[country].active[branch as usize] = Some(tech);
        }
        WorldCommand::Build {
            country,
            node,
            building,
        } => {
            let method = method_to_build(state, defs, country, node, building)
                .expect("I2: a checked command stays valid until the next tick");
            let work = Work::Building {
                building_type: building,
                method,
            };
            economy::queue_construction(state, defs, node, work, None);
        }
        WorldCommand::SetMethod {
            building, method, ..
        } => {
            let current = state.buildings.method[building];
            state.buildings.pending[building] = (method != current).then_some(method);
        }
        WorldCommand::SetTariff {
            country,
            partner,
            good,
            permille,
        } => {
            // A law enacted earlier on the same day may forbid the rate.
            let limits = tariff_limits(defs, state.countries.laws[country]);
            state.countries.tariffs[country][partner][good] = limits.nearest(share(permille));
        }
        WorldCommand::UpgradeLink { node, link, .. } => {
            economy::queue_construction(state, defs, node, Work::Link(link), None);
        }
        WorldCommand::SetLinkPriority { link, priority, .. } => {
            state.links.priority[link] = priority;
        }
        // An earlier command of the same day may have cancelled the project. Then nothing is left
        // to do.
        WorldCommand::CancelProject { project, .. } => {
            economy::cancel_project(state, defs, project);
            forces::cancel(state, project);
        }
        WorldCommand::MoveProject { project, place, .. } => {
            economy::move_project(state, project, place);
            forces::reorder(state, project, place);
        }
        WorldCommand::SetIncomeTax { country, permille } => {
            budget::set_rate(state, defs, country, Rate::IncomeTax, share(permille));
        }
        WorldCommand::SetRate {
            country,
            rate,
            thousandths,
        } => {
            let value = f64::from(thousandths) / 1000.0;
            budget::set_rate(state, defs, country, rate, value);
        }
        WorldCommand::AutomateRates { country, on } => state.countries.automated[country] = on,
        WorldCommand::Borrow { country, pounds } => {
            economy::borrow(state, defs, country, pounds.into());
        }
        WorldCommand::Repay { country, pounds } => {
            economy::repay(state, defs, country, pounds.into());
        }
        // Another command of the same day may have changed what it needs.
        WorldCommand::GrantCharter { country, company } => {
            if check(state, defs, command).is_ok() {
                economy::companies::grant(state, defs, country, company);
            }
        }
        WorldCommand::EnactLaw { country, law } => enact(state, defs, country, law),
        WorldCommand::SetResearchShares {
            country,
            industry,
            society,
            military,
        } => {
            state.countries.research[country].shares = ResearchShares {
                industry: share(industry),
                society: share(society),
                military: share(military),
            };
        }
        WorldCommand::ClaimFrontier { country, node } => {
            if state.nodes.colony[node].is_none() {
                crate::diplomacy::break_partition(state, defs, country, node);
            }
            government::claim(state, defs, country, node);
        }
        WorldCommand::AbandonColony { country, node } => {
            government::abandon(state, country, node);
        }
        WorldCommand::SaveDesign { country, parts } => {
            state.forces.designs.save(country, parts);
        }
        WorldCommand::OrderUnits {
            building,
            design,
            count,
            ..
        } => forces::order_units(state, defs, building, design, count),
        WorldCommand::MoveFormation {
            formation, node, ..
        } => forces::order_move(state, defs, formation, node),
        // Another country's command of the same day may have changed what these need.
        WorldCommand::ProposePact { .. }
        | WorldCommand::AnswerPact { .. }
        | WorldCommand::EndTreaty { .. }
        | WorldCommand::StartPlay { .. }
        | WorldCommand::DeclareWar { .. }
        | WorldCommand::Concede { .. }
        | WorldCommand::OfferPeace { .. }
        | WorldCommand::AcceptPeace { .. }
        | WorldCommand::JoinSide { .. }
        | WorldCommand::RefuseCall { .. }
        | WorldCommand::AddDemand { .. }
        | WorldCommand::CallConference { .. }
        | WorldCommand::OfferDeal { .. }
        | WorldCommand::AcceptDeal { .. }
        | WorldCommand::AnswerDeal { .. } => {
            if check(state, defs, command).is_ok() {
                diplomacy::apply(state, defs, command);
            }
        }
        WorldCommand::SetMission {
            formation, mission, ..
        } => {
            if check(state, defs, command).is_ok() {
                state.forces.formations.mission[formation] = mission;
            }
        }
    }
}
