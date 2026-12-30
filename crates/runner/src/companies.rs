//! Rows about companies and the links that some of them run.

use defs::{CompanyId, CompanyRow, IdVec, LinkId, LinkRow};
use sim::World;

pub(crate) fn rows(world: &World) -> IdVec<CompanyId, CompanyRow> {
    let companies = &world.state().companies;
    let main_goods = world.main_goods();
    let row = |id| CompanyRow {
        country: world.state().country_of(id),
        home: companies.home[id],
        industry: companies.industry[id],
        is_open: companies.is_open(id),
        main_good: main_goods[id],
        has_charter: world.explain_charter_days(id, None) > 0.0,
    };
    companies.home.ids().map(row).collect()
}

pub(crate) fn links(world: &World) -> IdVec<LinkId, LinkRow> {
    let priority = &world.state().links.priority;
    let row = |link| LinkRow {
        priority: priority[link],
        carriers: world.carriers(link),
    };
    priority.ids().map(row).collect()
}
