//! Construction queues: each node builds its first project from delivered goods.

use defs::{BuildingTypeId, CountryId, Defs, GoodId, MethodId, NodeId};

use super::{is_public, running_cost};
use crate::state::{no_goods, Goods, Posting, Project, State};

pub(crate) fn queue(
    state: &mut State,
    defs: &Defs,
    node: NodeId,
    building_type: BuildingTypeId,
    method: MethodId,
) {
    state.nodes.projects[node].push(Project {
        building_type,
        method,
        delivered: no_goods(defs),
        days_worked: 0,
    });
}

/// The materials of one level and the equipment for its method.
fn needed(defs: &Defs, project: &Project) -> Goods {
    let mut needed = no_goods(defs);
    let materials = &defs.buildings[project.building_type].construction_cost;
    for item in materials
        .iter()
        .chain(&defs.methods[project.method].equipment)
    {
        needed[item.good] += item.amount;
    }
    needed
}

pub(super) fn missing(defs: &Defs, project: &Project) -> Vec<(GoodId, f64)> {
    let needed = needed(defs, project);
    needed
        .ids()
        .map(|good| (good, needed[good] - project.delivered[good]))
        .filter(|(_, amount)| *amount > 0.0)
        .collect()
}

/// One day of work on the first project of every queue. A day uses up its part of every
/// good, so work stands still until enough of all of them has arrived.
pub(super) fn work(state: &mut State, defs: &Defs) {
    for node in state.nodes.owner.ids() {
        let Some(country) = state.nodes.owner[node] else {
            continue;
        };
        let Some(project) = state.nodes.projects[node].first_mut() else {
            continue;
        };
        let days = defs.buildings[project.building_type].construction_days;
        let needed = needed(defs, project);
        let supplied = needed
            .ids()
            .filter(|good| needed[*good] > 0.0)
            .map(|good| project.delivered[good] / needed[good])
            .fold(1.0, f64::min);
        // The margin forgives rounding in deliveries.
        if f64::from(project.days_worked + 1) > supplied * f64::from(days) + 1e-6 {
            continue;
        }
        project.days_worked += 1;
        if project.days_worked == days {
            let project = state.nodes.projects[node].remove(0);
            open(state, defs, node, country, &project);
        }
    }
}

/// Add the finished level, with its equipment and, if it is to earn money, starting cash.
fn open(state: &mut State, defs: &Defs, node: NodeId, country: CountryId, project: &Project) {
    let Project {
        building_type,
        method,
        ..
    } = *project;
    let standing = state.building_at(node, building_type);
    let building = match standing {
        Some(building) => {
            state.buildings.level[building] += 1;
            building
        }
        None => state
            .buildings
            .add_empty(defs, node, building_type, method, 1),
    };
    // The building may have switched methods since. Then the equipment is kept as spares.
    let place = if state.buildings.method[building] == method {
        &mut state.buildings.equipment
    } else {
        &mut state.buildings.buffer
    };
    for item in &defs.methods[method].equipment {
        place[building][item.good] += item.amount;
    }
    if is_public(defs, state.buildings.method[building]) {
        return;
    }
    let wage = |profession| {
        let local =
            state.pops.node.ids().find(|pop| {
                state.pops.node[*pop] == node && state.pops.profession[*pop] == profession
            });
        local.map_or(0.0, |pop| state.pops.wage[pop])
    };
    let price = &state.nodes.market[node].price;
    let weekly = running_cost(defs, state.buildings.method[building], price, wage);
    let capital = weekly * defs.economy.industry.working_capital_weeks;
    state.buildings.cash[building] += capital;
    state
        .countries
        .post(country, Posting::StartupCapital, -capital);
}
