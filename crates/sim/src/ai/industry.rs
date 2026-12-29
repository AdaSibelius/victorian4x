//! Where a country builds, what it modernizes, and what it studies.

use defs::{
    BuildingId, CountryId, Defs, LinkId, MethodId, NodeId, TechBranch, TechId, Work, WorldCommand,
};

use super::{budget, order};
use crate::state::State;
use crate::{command, economy};

/// Study something in every branch, and put money to work as long as it pays.
pub(super) fn invest(state: &mut State, defs: &Defs, country: CountryId) {
    study(state, defs, country);
    for _ in projects(state, country)..defs.ai.industry.projects as usize {
        let affordable = budget(state, defs, country);
        let plan = best_plan(state, defs, country).filter(|plan| plan.cost <= affordable);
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

/// Buildings, links, and changes of method that a country is working on.
pub(super) fn projects(state: &State, country: CountryId) -> usize {
    let governed = |node: NodeId| state.governor(node) == Some(country);
    let sites = state.nodes.projects.ids().filter(|node| governed(*node));
    let queued: usize = sites.map(|node| state.nodes.projects[node].len()).sum();
    let buildings = &state.buildings;
    let changing =
        |id: &BuildingId| buildings.pending[*id].is_some() && governed(buildings.node[*id]);
    queued + buildings.node.ids().filter(changing).count()
}

/// Whether it is in a queue, at one node or anywhere.
fn is_under_way(state: &State, work: Work, node: Option<NodeId>) -> bool {
    let queues = state.nodes.projects.ids();
    let mut queues = queues.filter(|at| node.is_none_or(|node| node == *at));
    queues.any(|at| state.nodes.projects[at].iter().any(|p| p.work == work))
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
    pub(super) fn weeks_to_pay_back(&self) -> f64 {
        if self.gain > 0.0 {
            self.cost / self.gain
        } else {
            f64::INFINITY
        }
    }
}

/// A link that is full holds everything else back, so it comes first. Then comes whatever pays for
/// itself the soonest.
fn best_plan(state: &State, defs: &Defs, country: CountryId) -> Option<Plan> {
    if let Some(plan) = widen_full_link(state, defs, country) {
        return Some(plan);
    }
    let weeks = Plan::weeks_to_pay_back;
    let mut plans = new_levels(state, defs, country);
    plans.extend(new_methods(state, defs, country));
    plans.retain(|plan| weeks(plan) <= defs.ai.industry.payback_weeks);
    plans
        .into_iter()
        .min_by(|a, b| weeks(a).total_cmp(&weeks(b)))
}

pub(super) fn new_levels(state: &State, defs: &Defs, country: CountryId) -> Vec<Plan> {
    let mut plans = Vec::new();
    let nodes = state.nodes.owner.ids();
    for node in nodes.filter(|node| state.governor(*node) == Some(country)) {
        for building in defs.buildings.ids() {
            let method = command::method_to_build(state, defs, country, node, building);
            let method = method.ok();
            let started = |method: &MethodId| {
                let work = Work::Building {
                    building_type: building,
                    method: *method,
                };
                is_under_way(state, work, Some(node))
            };
            let method = method
                .filter(|method| !started(method) && economy::has_room(state, defs, node, *method));
            if let Some(method) = method {
                plans.push(Plan {
                    command: WorldCommand::Build {
                        country,
                        node,
                        building,
                    },
                    cost: economy::outlay(state, defs, node, building, method),
                    gain: economy::profit(state, defs, node, method),
                });
            }
        }
    }
    plans
}

fn new_methods(state: &State, defs: &Defs, country: CountryId) -> Vec<Plan> {
    let buildings = &state.buildings;
    let mut plans = Vec::new();
    let settled = |building: &BuildingId| buildings.pending[*building].is_none();
    for building in buildings.node.ids().filter(settled) {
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
                || !economy::has_room(state, defs, node, method)
            {
                continue;
            }
            let price = &state.nodes.market[node].price;
            let [before, after] =
                [current, method].map(|method| economy::profit(state, defs, node, method));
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
fn widen_full_link(state: &State, defs: &Defs, country: CountryId) -> Option<Plan> {
    let load = |link: LinkId| economy::link_load(defs, state, link);
    let started = |link: LinkId| is_under_way(state, Work::Link(link), None);
    let full = defs.scenario.links.ids().filter_map(|link| {
        let def = &defs.scenario.links[link];
        let mut ends = [def.from, def.to].into_iter();
        let node = ends.find(|node| state.governor(*node) == Some(country))?;
        (load(link) >= defs.ai.industry.link_load && !started(link)).then_some((link, node))
    });
    let (link, node) = full.max_by(|(a, _), (b, _)| load(*a).total_cmp(&load(*b)))?;
    let price = &state.nodes.market[node].price;
    let materials = &defs.link_modes[defs.scenario.links[link].mode].upgrade_cost;
    Some(Plan {
        command: WorldCommand::UpgradeLink {
            country,
            node,
            link,
        },
        cost: economy::basket_cost(materials, price),
        gain: 0.0,
    })
}
