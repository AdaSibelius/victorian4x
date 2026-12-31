//! Where a country builds, what it modernizes, and what it studies.

use defs::{
    BuildingId, BuildingTypeId, CountryId, Defs, LinkId, MethodId, NodeId, TechBranch, TechId,
    Work, WorldCommand,
};

use super::{budget, order};
use crate::state::State;
use crate::{command, economy};

/// Study something in every branch, and put money to work as long as it pays.
pub(super) fn invest(state: &mut State, defs: &Defs, roster: &economy::Roster, country: CountryId) {
    study(state, defs, country);
    for _ in projects(state, country)..defs.ai.industry.projects as usize {
        let affordable = budget(state, defs, country);
        let plan = best_plan(state, defs, roster, country).filter(|plan| plan.cost <= affordable);
        if !plan.is_some_and(|plan| order(state, defs, plan.command)) {
            return;
        }
    }
}

/// The tech that takes the fewest points to finish comes first.
fn study(state: &mut State, defs: &Defs, country: CountryId) {
    for branch in TechBranch::ALL {
        let research = &state.countries.research[country];
        if research.active_in(branch).is_some() {
            continue;
        }
        let known = &state.countries.techs[country];
        let open = |id: &TechId| {
            let def = &defs.techs[*id];
            def.branch == branch
                && !known.contains(id)
                && def.requires.iter().all(|needed| known.contains(needed))
        };
        let left = |id: &TechId| {
            defs.techs[*id].cost - research.progress.get(id).copied().unwrap_or_default()
        };
        let techs = defs.techs.ids().filter(open);
        if let Some(tech) = techs.min_by(|a, b| left(a).total_cmp(&left(b))) {
            order(state, defs, WorldCommand::SetResearch { country, tech });
        }
    }
}

/// Buildings, links, and changes of method that a country is working on, without those of companies.
pub(super) fn projects(state: &State, country: CountryId) -> usize {
    let governed = |node: NodeId| state.governor(node) == Some(country);
    let sites = state.nodes.projects.ids().filter(|node| governed(*node));
    let queues = sites.flat_map(|node| &state.nodes.projects[node]);
    let companies = &state.companies.projects;
    let queued = queues.filter(|project| !companies.contains_key(&project.id));
    let queued = queued.count();
    let buildings = &state.buildings;
    let changing =
        |id: &BuildingId| buildings.pending[*id].is_some() && governed(buildings.node[*id]);
    queued + buildings.node.ids().filter(changing).count()
}

/// Whether it is in a queue, at one node or anywhere.
pub(super) fn is_under_way(state: &State, work: Work, node: Option<NodeId>) -> bool {
    match node {
        Some(at) => state.nodes.projects[at].iter().any(|p| p.work == work),
        None => state
            .nodes
            .projects
            .ids()
            .any(|at| state.nodes.projects[at].iter().any(|p| p.work == work)),
    }
}

/// Something to spend money on.
pub(super) struct Plan {
    pub(super) command: WorldCommand,
    /// Pounds.
    pub(super) cost: f64,
    /// Pounds a week.
    gain: f64,
}

impl Plan {
    /// With a tax on the gain, as a share of it.
    pub(super) fn weeks_to_pay_back(&self, tax: f64) -> f64 {
        let gain = self.gain * (1.0 - tax);
        if gain > 0.0 {
            self.cost / gain
        } else {
            f64::INFINITY
        }
    }

    /// Where it adds a level, and to what.
    pub(super) fn site(&self) -> Option<(NodeId, BuildingTypeId)> {
        match self.command {
            WorldCommand::Build { node, building, .. } => Some((node, building)),
            _ => None,
        }
    }

    /// The same as a project that somebody else than the state pays for.
    pub(super) fn work(
        &self,
        state: &State,
        defs: &Defs,
        country: CountryId,
    ) -> Option<(NodeId, Work)> {
        let (node, building_type) = self.site()?;
        let method = command::method_to_build(state, defs, country, node, building_type).ok()?;
        let work = Work::Building {
            building_type,
            method,
        };
        Some((node, work))
    }
}

/// A link that is full holds everything else back, so it comes first. Then comes whatever pays for
/// itself the soonest.
fn best_plan(
    state: &State,
    defs: &Defs,
    roster: &economy::Roster,
    country: CountryId,
) -> Option<Plan> {
    if let Some(plan) = widen_full_link(state, defs, roster, country) {
        return Some(plan);
    }
    let weeks = |plan: &Plan| plan.weeks_to_pay_back(0.0);
    let mut plans = new_levels(state, defs, roster, country);
    plans.extend(new_methods(state, defs, roster, country));
    plans.retain(|plan| {
        weeks(plan) <= defs.ai.industry.payback_weeks
            && command::check(state, defs, plan.command).is_ok()
    });
    plans
        .into_iter()
        .min_by(|a, b| weeks(a).total_cmp(&weeks(b)))
}

pub(super) fn new_levels(
    state: &State,
    defs: &Defs,
    roster: &economy::Roster,
    country: CountryId,
) -> Vec<Plan> {
    let mut plans = Vec::new();
    let nodes = state.nodes.owner.ids();
    for node in nodes.filter(|node| state.governor(*node) == Some(country)) {
        for building in defs.buildings.ids() {
            let existing = roster.building_at(state, node, building);
            let method = command::method_for(state, defs, country, existing, building).ok();
            let started = |method: &MethodId| {
                let work = Work::Building {
                    building_type: building,
                    method: *method,
                };
                is_under_way(state, work, Some(node))
            };
            let method = method.filter(|method| {
                !started(method) && economy::has_room(state, defs, roster, node, *method)
            });
            if let Some(method) = method {
                plans.push(Plan {
                    command: WorldCommand::Build {
                        country,
                        node,
                        building,
                    },
                    cost: economy::outlay(state, defs, roster, node, building, method),
                    gain: economy::profit(state, defs, roster, node, method),
                });
            }
        }
    }
    plans
}

fn new_methods(
    state: &State,
    defs: &Defs,
    roster: &economy::Roster,
    country: CountryId,
) -> Vec<Plan> {
    let buildings = &state.buildings;
    let mut plans = Vec::new();
    let eligible = |building: &BuildingId| {
        buildings.pending[*building].is_none()
            && state.governor(buildings.node[*building]) == Some(country)
    };
    for building in buildings.node.ids().filter(eligible) {
        let (node, current) = (buildings.node[building], buildings.method[building]);
        let levels = f64::from(buildings.level[building]);
        let kind = buildings.building_type[building];
        let others = defs.buildings[kind].methods.iter();
        for method in others.copied().filter(|method| *method != current) {
            let command = WorldCommand::SetMethod {
                country,
                building,
                method,
            };
            if command::check(state, defs, command).is_err()
                || !economy::has_room(state, defs, roster, node, method)
            {
                continue;
            }
            let price = &state.nodes.market[node].price;
            let [before, after] =
                [current, method].map(|method| economy::profit(state, defs, roster, node, method));
            plans.push(Plan {
                command,
                cost: levels * economy::basket_cost(&defs.methods[method].equipment, price),
                gain: levels * (after - before),
            });
        }
    }
    plans
}

/// The fullest link that a node of the country can work on, unless even that has room.
fn widen_full_link(
    state: &State,
    defs: &Defs,
    roster: &economy::Roster,
    country: CountryId,
) -> Option<Plan> {
    let load = |link: LinkId| economy::link_load(defs, state, link);
    let started = |link: LinkId| is_under_way(state, Work::Link(link), None);
    let full = defs.scenario.links.ids().filter_map(|link| {
        let def = &defs.scenario.links[link];
        let mut ends = [def.from, def.to].into_iter();
        let node = ends.find(|node| state.governor(*node) == Some(country))?;
        (load(link) >= defs.ai.industry.link_load && !started(link)).then_some((link, node))
    });
    let (link, node) = full.max_by(|(a, _), (b, _)| load(*a).total_cmp(&load(*b)))?;
    Some(Plan {
        command: WorldCommand::UpgradeLink {
            country,
            node,
            link,
        },
        cost: economy::upgrade_outlay(state, defs, roster, node, link),
        gain: 0.0,
    })
}
