//! What each world command requires.

mod apply;
mod budget;
mod companies;
mod diplomacy;
mod forces;
mod government;
mod rejection;

use defs::{
    BuildingId, BuildingTypeId, CountryId, Defs, LinkId, MethodId, NodeId, ProjectId, Rate, TechId,
    WorldCommand,
};

use crate::government::tariff_limits;
use crate::state::State;

pub(crate) use apply::apply;
pub(crate) use budget::bounds;
pub use rejection::CommandRejection;

/// Commands are checked when submitted and applied by the next tick, before anything else in it.
pub(crate) fn check(
    state: &State,
    defs: &Defs,
    command: WorldCommand,
) -> Result<(), CommandRejection> {
    match command {
        WorldCommand::SetResearch { country, tech } => {
            government::research(state, defs, country, tech)
        }
        WorldCommand::Build {
            country,
            node,
            building,
        } => {
            controls(state, defs, country, node)?;
            if defs.buildings.get(building).is_none() {
                return Err(CommandRejection::UnknownBuildingType);
            }
            method_to_build(state, defs, country, node, building)?;
            companies::may_open(state, defs, country, node, building)
        }
        WorldCommand::SetMethod {
            country,
            building,
            method,
        } => {
            let node = state.buildings.node.get(building);
            let node = *node.ok_or(CommandRejection::UnknownBuilding)?;
            controls(state, defs, country, node)?;
            let offered = &defs.buildings[state.buildings.building_type[building]].methods;
            if !offered.contains(&method) {
                return Err(CommandRejection::MethodNotOffered);
            }
            unlocked(state, defs, country, method)
        }
        WorldCommand::SetTariff {
            country,
            partner,
            good,
            permille,
        } => {
            known_country(defs, country)?;
            known_country(defs, partner)?;
            if country == partner {
                return Err(CommandRejection::TariffOnItself);
            }
            if defs.goods.get(good).is_none() {
                return Err(CommandRejection::UnknownGood);
            }
            let limits = tariff_limits(defs, state.countries.laws[country]);
            government::lawful(limits, permille)
        }
        WorldCommand::UpgradeLink {
            country,
            node,
            link,
        } => {
            controls(state, defs, country, node)?;
            if !ends(defs, link)?.contains(&node) {
                return Err(CommandRejection::LinkElsewhere);
            }
            let mode = defs.scenario.links[link].mode;
            knows(state, country, defs.link_modes[mode].unlocked_by)
        }
        WorldCommand::SetLinkPriority { country, link, .. } => {
            known_country(defs, country)?;
            let mut owners = ends(defs, link)?
                .map(|node| state.governor(node))
                .into_iter();
            if owners.any(|owner| owner == Some(country)) {
                Ok(())
            } else {
                Err(CommandRejection::NotInControl)
            }
        }
        WorldCommand::CancelProject { country, project }
        | WorldCommand::MoveProject {
            country, project, ..
        } => queued(state, defs, country, project),
        WorldCommand::SetIncomeTax { country, permille } => {
            budget::rate(state, defs, country, Rate::IncomeTax, share(permille))
        }
        WorldCommand::SetRate {
            country,
            rate,
            thousandths,
        } => budget::rate(state, defs, country, rate, f64::from(thousandths) / 1000.0),
        WorldCommand::AutomateRates { country, .. } => known_country(defs, country),
        WorldCommand::Borrow { country, .. } => budget::borrow(state, defs, country),
        WorldCommand::Repay { country, .. } => budget::repay(state, defs, country),
        WorldCommand::GrantCharter { country, company } => {
            companies::charter(state, defs, country, company)
        }
        WorldCommand::EnactLaw { country, law } => government::law(state, defs, country, law),
        WorldCommand::SetResearchShares {
            country,
            industry,
            society,
            military,
        } => government::shares(defs, country, [industry, society, military]),
        WorldCommand::ClaimFrontier { country, node } => {
            government::claim(state, defs, country, node)
        }
        WorldCommand::AbandonColony { country, node } => {
            government::abandon(state, defs, country, node)
        }
        WorldCommand::SaveDesign { country, parts } => forces::design(state, defs, country, &parts),
        WorldCommand::OrderUnits {
            country,
            building,
            design,
            count,
        } => forces::order(state, defs, country, building, design, count),
        WorldCommand::MoveFormation {
            country,
            formation,
            node,
        } => forces::movement(state, defs, country, formation, node),
        WorldCommand::SetMission {
            country,
            formation,
            mission,
        } => forces::mission(state, defs, country, formation, mission),
        WorldCommand::ProposePact { country, .. }
        | WorldCommand::AnswerPact { country, .. }
        | WorldCommand::EndTreaty { country, .. }
        | WorldCommand::StartPlay { country, .. }
        | WorldCommand::DeclareWar { country, .. }
        | WorldCommand::Concede { country, .. }
        | WorldCommand::OfferPeace { country, .. }
        | WorldCommand::AcceptPeace { country, .. }
        | WorldCommand::JoinSide { country, .. }
        | WorldCommand::RefuseCall { country, .. }
        | WorldCommand::AddDemand { country, .. }
        | WorldCommand::CallConference { country, .. }
        | WorldCommand::OfferDeal { country, .. }
        | WorldCommand::AcceptDeal { country, .. }
        | WorldCommand::AnswerDeal { country, .. } => {
            known_country(defs, country)?;
            diplomacy::check(state, defs, command)
        }
    }
}

fn share(permille: u16) -> f64 {
    f64::from(permille) / 1000.0
}

fn queued(
    state: &State,
    defs: &Defs,
    country: CountryId,
    project: ProjectId,
) -> Result<(), CommandRejection> {
    let site = state.find_project(project).map(|(node, _)| node);
    let yard = state.find_unit_order(project).map(|(yard, _)| yard);
    let node = site.or_else(|| yard.map(|yard| state.buildings.node[yard]));
    let node = node.ok_or(CommandRejection::UnknownProject)?;
    controls(state, defs, country, node)
}

fn ends(defs: &Defs, link: LinkId) -> Result<[NodeId; 2], CommandRejection> {
    let def = defs.scenario.links.get(link);
    def.map(|def| [def.from, def.to])
        .ok_or(CommandRejection::UnknownLink)
}

fn known_country(defs: &Defs, country: CountryId) -> Result<(), CommandRejection> {
    let def = defs.scenario.countries.get(country);
    def.map(|_| ()).ok_or(CommandRejection::UnknownCountry)
}

fn controls(
    state: &State,
    defs: &Defs,
    country: CountryId,
    node: NodeId,
) -> Result<(), CommandRejection> {
    known_country(defs, country)?;
    if state.nodes.owner.get(node).is_none() {
        return Err(CommandRejection::UnknownNode);
    }
    if state.governor(node) != Some(country) {
        return Err(CommandRejection::NotInControl);
    }
    Ok(())
}

fn unlocked(
    state: &State,
    defs: &Defs,
    country: CountryId,
    method: MethodId,
) -> Result<(), CommandRejection> {
    knows(state, country, defs.methods[method].unlocked_by)
}

fn knows(
    state: &State,
    country: CountryId,
    needed: Option<TechId>,
) -> Result<(), CommandRejection> {
    match needed {
        Some(tech) if !state.countries.techs[country].contains(&tech) => {
            Err(CommandRejection::MissingTech(tech))
        }
        _ => Ok(()),
    }
}

/// An expansion is equipped for the method in use; a new building for the first one listed
/// that the country can use.
pub(crate) fn method_to_build(
    state: &State,
    defs: &Defs,
    country: CountryId,
    node: NodeId,
    building_type: BuildingTypeId,
) -> Result<MethodId, CommandRejection> {
    method_for(
        state,
        defs,
        country,
        state.building_at(node, building_type),
        building_type,
    )
}

pub(crate) fn method_for(
    state: &State,
    defs: &Defs,
    country: CountryId,
    existing: Option<BuildingId>,
    building_type: BuildingTypeId,
) -> Result<MethodId, CommandRejection> {
    if let Some(building) = existing {
        return Ok(state.buildings.method[building]);
    }
    let methods = &defs.buildings[building_type].methods;
    let usable = |method: &&MethodId| unlocked(state, defs, country, **method).is_ok();
    match methods.iter().find(usable) {
        Some(method) => Ok(*method),
        None => Err(unlocked(state, defs, country, methods[0])
            .expect_err("a method that cannot be used has a reason")),
    }
}
