//! Construction queues: each node builds its first project from delivered goods.

use defs::{
    Amount, BuildingId, BuildingTypeId, Cause, CountryId, Defs, GoodId, LinkModeDef, MethodId,
    NodeId, Posting, ProjectId, Term, Work,
};

use super::{backing, companies, is_public, local_wage, materials, prospects, running_cost};
use crate::explain::Sum;
use crate::state::{no_goods, Goods, Project, Source, State};

pub(super) const WEEK: f64 = 7.0;
/// The part of a day that rounding in deliveries and wages may miss.
const ROUNDING: f64 = 1e-6;

/// The state pays for a project without a `purse`.
pub(crate) fn queue(state: &mut State, defs: &Defs, node: NodeId, work: Work, purse: Option<f64>) {
    let id = ProjectId(state.nodes.projects_queued);
    state.nodes.projects_queued += 1;
    state.nodes.projects[node].push(Project {
        id,
        work,
        delivered: no_goods(defs),
        days_worked: 0,
        days_paid: 0.0,
        purse,
    });
}

/// The goods on its site are lost, like the equipment of a method given up. Owners get back what they
/// have not spent.
pub(crate) fn cancel(state: &mut State, defs: &Defs, project: ProjectId) {
    if let Some((node, at)) = state.find_project(project) {
        let project = state.nodes.projects[node].remove(at);
        if let Some(pounds) = project.purse {
            if !companies::give_back(state, project.id, pounds) {
                backing::give_back(state, defs, node, pounds);
            }
        }
    }
}

/// `place` counts from 0; one past the end is the end.
pub(crate) fn reorder(state: &mut State, project: ProjectId, place: u32) {
    if let Some((node, at)) = state.find_project(project) {
        let queue = &mut state.nodes.projects[node];
        let moved = queue.remove(at);
        queue.insert((place as usize).min(queue.len()), moved);
    }
}

/// Share of the days of work that are done.
pub(crate) fn explain_progress(defs: &Defs, project: &Project, out: Option<&mut Vec<Term>>) -> f64 {
    let days = days(defs, project.work);
    let left = f64::from(days - project.days_worked) / f64::from(days);
    let mut sum = Sum::new(out);
    sum.add(Cause::Whole, 1.0);
    sum.add(Cause::DaysLeft, -left);
    sum.total()
}

/// Share of the needed goods that were delivered, each counted by its cost at base prices.
pub(crate) fn explain_materials(
    defs: &Defs,
    project: &Project,
    out: Option<&mut Vec<Term>>,
) -> f64 {
    materials::explain_delivered(defs, &needed(defs, project), &project.delivered, out)
}

/// The materials of one level and, for a building, the equipment for its method.
fn needed(defs: &Defs, project: &Project) -> Goods {
    let (materials, equipment): (&[Amount], &[Amount]) = match project.work {
        Work::Building {
            building_type,
            method,
        } => (
            &defs.buildings[building_type].construction_cost,
            &defs.methods[method].equipment,
        ),
        Work::Link(link) => {
            let mode: &LinkModeDef = &defs.link_modes[defs.scenario.links[link].mode];
            (&mode.upgrade_cost, &[])
        }
    };
    let mut needed = no_goods(defs);
    for item in materials.iter().chain(equipment) {
        needed[item.good] += item.amount;
    }
    needed
}

fn days(defs: &Defs, work: Work) -> u32 {
    match work {
        Work::Building { building_type, .. } => defs.buildings[building_type].construction_days,
        Work::Link(_) => defs.economy.freight.link_upgrade_days,
    }
}

pub(super) fn missing(defs: &Defs, project: &Project) -> Vec<(GoodId, f64)> {
    materials::missing(&needed(defs, project), &project.delivered)
}

/// Days of work that the goods on site allow and for which nobody is paid yet, up to a week.
pub(super) fn days_to_hire_for(defs: &Defs, project: &Project) -> f64 {
    let days = f64::from(days(defs, project.work));
    let supplied = materials::supplied(&needed(defs, project), &project.delivered);
    let possible = (supplied * days + ROUNDING).floor() - f64::from(project.days_worked);
    possible.min(WEEK) - project.days_paid
}

/// Pounds that the goods still missing at a project and the rest of its work cost today.
pub(super) fn cost_to_finish(state: &State, defs: &Defs, node: NodeId, project: &Project) -> f64 {
    let price = &state.nodes.market[node].price;
    let missing = missing(defs, project).into_iter();
    let goods: f64 = missing.map(|(good, amount)| amount * price[good]).sum();
    let left = f64::from(days(defs, project.work) - project.days_worked) - project.days_paid;
    goods + prospects::builders(state, defs, node, left.max(0.0))
}

/// One day of work on the first project of every queue. A day uses up its part of every
/// good, so work stands still until enough of all of them has arrived and a crew is hired.
pub(super) fn work(state: &mut State, defs: &Defs) {
    for node in state.nodes.owner.ids() {
        let Some(country) = state.governor(node) else {
            continue;
        };
        let Some(project) = state.nodes.projects[node].first_mut() else {
            continue;
        };
        let days = days(defs, project.work);
        let supplied = materials::supplied(&needed(defs, project), &project.delivered);
        if f64::from(project.days_worked + 1) > supplied * f64::from(days) + ROUNDING {
            continue;
        }
        if defs.livelihoods.building.crew > 0 {
            if project.days_paid < 1.0 - ROUNDING {
                continue;
            }
            project.days_paid = (project.days_paid - 1.0).max(0.0);
        }
        project.days_worked += 1;
        if project.days_worked == days {
            let done = state.nodes.projects[node].remove(0);
            finish(state, defs, (node, country), done);
        }
    }
}

/// Open the new level, and hand over the money that is left of it.
fn finish(state: &mut State, defs: &Defs, (node, country): (NodeId, CountryId), done: Project) {
    let company = state.companies.projects.remove(&done.id);
    let company = company.zip(done.purse);
    match (done.work, company) {
        (Work::Link(link), company) => {
            state.links.level[link] += 1;
            if let Some((company, pounds)) = company {
                companies::finish_link(state, company, pounds);
            }
        }
        (
            Work::Building {
                building_type,
                method,
            },
            company,
        ) => {
            let is_new = state.building_at(node, building_type).is_none();
            let building = open(state, defs, node, building_type, method);
            match company {
                Some((company, pounds)) => {
                    companies::finish_building(state, company, (building, is_new), pounds);
                }
                None => endow(state, defs, country, building, done.purse),
            }
        }
    }
}

/// Add the finished level, with its equipment.
fn open(
    state: &mut State,
    defs: &Defs,
    node: NodeId,
    building_type: BuildingTypeId,
    method: MethodId,
) -> BuildingId {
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
    building
}

/// Starting cash for a new level that is to earn money: what owners have left of theirs, or a grant
/// of the state, as far as it has the money.
fn endow(
    state: &mut State,
    defs: &Defs,
    country: CountryId,
    building: BuildingId,
    purse: Option<f64>,
) {
    if let Some(pounds) = purse {
        state.buildings.cash[building] += pounds;
        return;
    }
    if is_public(defs, state.buildings.method[building]) {
        return;
    }
    let node = state.buildings.node[building];
    let capital = working_capital(state, defs, node, state.buildings.method[building]);
    let capital = capital.min(state.countries.treasury[country].max(0.0));
    state.buildings.cash[building] += capital;
    if let Some(site) = state.companies.sites.get_mut(&building) {
        // A grant is no profit.
        site.cash_before += capital;
    }
    let source = Source::Building(building);
    state
        .countries
        .post(country, Posting::StartupCapital, source, -capital);
}

/// Pounds that one level gets to start with.
pub(super) fn working_capital(state: &State, defs: &Defs, node: NodeId, method: MethodId) -> f64 {
    let price = &state.nodes.market[node].price;
    let weekly = running_cost(defs, method, price, |profession| {
        local_wage(state, defs, node, profession).unwrap_or(0.0)
    });
    weekly * defs.economy.industry.working_capital_weeks
}
