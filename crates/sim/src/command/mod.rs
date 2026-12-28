//! What each world command requires and does.

mod government;
mod rejection;

use defs::{
    BuildingTypeId, CountryId, Defs, LinkId, MethodId, NodeId, ProjectId, ResearchShares, TechId,
    Work, WorldCommand,
};

use crate::economy;
use crate::government::{enact, tariff_limits, tax_limits};
use crate::state::State;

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
            method_to_build(state, defs, country, node, building).map(|_| ())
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
                .map(|node| state.nodes.owner[node])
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
            known_country(defs, country)?;
            if permille > 1000 {
                return Err(CommandRejection::TaxAboveIncome);
            }
            let limits = tax_limits(defs, state.countries.laws[country]);
            government::lawful(limits, permille)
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
    let found = state.find_project(project);
    let (node, _) = found.ok_or(CommandRejection::UnknownProject)?;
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
    match state.nodes.owner.get(node) {
        None => Err(CommandRejection::UnknownNode),
        Some(owner) if *owner != Some(country) => Err(CommandRejection::NotInControl),
        Some(_) => Ok(()),
    }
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
fn method_to_build(
    state: &State,
    defs: &Defs,
    country: CountryId,
    node: NodeId,
    building_type: BuildingTypeId,
) -> Result<MethodId, CommandRejection> {
    if let Some(building) = state.building_at(node, building_type) {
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

/// `command` has passed [`check`].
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
            economy::queue_construction(state, defs, node, work);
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
            economy::queue_construction(state, defs, node, Work::Link(link));
        }
        WorldCommand::SetLinkPriority { link, priority, .. } => {
            state.links.priority[link] = priority;
        }
        // An earlier command of the same day may have cancelled the project. Then nothing is left
        // to do.
        WorldCommand::CancelProject { project, .. } => economy::cancel_project(state, project),
        WorldCommand::MoveProject { project, place, .. } => {
            economy::move_project(state, project, place);
        }
        WorldCommand::SetIncomeTax { country, permille } => {
            let limits = tax_limits(defs, state.countries.laws[country]);
            state.countries.income_tax[country] = limits.nearest(share(permille));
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
            crate::government::claim(state, defs, country, node);
        }
        WorldCommand::AbandonColony { country, node } => {
            crate::government::abandon(state, country, node);
        }
    }
}
