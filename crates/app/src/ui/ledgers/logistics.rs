//! F5: roads, canals, railways, and sea lanes.

use defs::{CompanyId, LinkId, Measure};

use super::table::{self, Cell, Column};
use crate::selection::Subject;
use crate::shell::Scope;
use crate::ui::orders;
use crate::ui::view::View;

const COLUMNS: [Column<LinkId>; 13] = [
    Column::new(
        "Link",
        205.0,
        Cell::Name(|facts, id| {
            let def = &facts.defs.scenario.links[*id];
            let name = format!("{} – {}", facts.node(def.from), facts.node(def.to));
            Some((name, Subject::Link(*id)))
        }),
    ),
    Column::new(
        "Mode",
        64.0,
        Cell::Text(|facts, id| facts.link_mode(*id).to_owned()),
    ),
    Column::new(
        "Level",
        42.0,
        Cell::Number(|_, id| Some(Measure::LinkLevel(*id))),
    ),
    Column::new(
        "Capacity",
        64.0,
        Cell::Number(|_, id| Some(Measure::LinkCapacity(*id))),
    ),
    Column::new(
        "Load",
        50.0,
        Cell::Number(|_, id| Some(Measure::LinkLoad(*id))),
    ),
    Column::new(
        "Cost/ton",
        62.0,
        Cell::Number(|_, id| Some(Measure::FreightCost(*id))),
    ),
    Column::new(
        "Surcharge",
        72.0,
        Cell::Number(|_, id| Some(Measure::CongestionSurcharge(*id))),
    ),
    Column::new(
        "Days",
        40.0,
        Cell::Number(|_, id| Some(Measure::TransitDays(*id))),
    ),
    Column::new(
        "Carrier",
        170.0,
        Cell::Name(|facts, id| {
            let carriers = facts.carriers_of(*id);
            let home = |id: &CompanyId| facts.snapshot.companies[*id].country;
            let homes = carriers.iter().filter_map(home);
            let names: Vec<_> = homes.map(|country| facts.country(country)).collect();
            let first = Subject::Company(*carriers.first()?);
            Some((names.join(" / "), first))
        }),
    ),
    Column::new(
        "Earned",
        60.0,
        Cell::Number(|facts, id| {
            facts.carriers_of(*id).first()?;
            Some(Measure::LinkEarnings(*id))
        }),
    ),
    Column::new(
        "Condition",
        70.0,
        Cell::Number(|facts, id| {
            facts.carriers_of(*id).first()?;
            Some(Measure::LinkCondition(*id))
        }),
    ),
    Column::new(
        "Carries first",
        112.0,
        Cell::Control(|ui, view, id| orders::priority(ui, view, *id)),
    ),
    Column::new(
        "",
        72.0,
        Cell::Control(|ui, view, id| orders::upgrade(ui, view, *id)),
    ),
];

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    let (facts, scope) = (view.facts, view.shell.scope);
    let ids = facts.snapshot.links.ids().filter(|id| {
        let def = &facts.defs.scenario.links[*id];
        scope == Scope::World || facts.is_ours(def.from) || facts.is_ours(def.to)
    });
    let rows = ids.collect();
    let subject = |id: &LinkId| Some(Subject::Link(*id));
    table::show(ui, view, "links", &COLUMNS, subject, rows);
}
