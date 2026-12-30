//! F4: buildings and what they make, and the construction queues.

use defs::{BuildingId, Measure, ProjectRow};

use super::table::{self, Cell, Column};
use crate::facts::{Facts, Order};
use crate::selection::Subject;
use crate::shell::Scope;
use crate::ui::orders;
use crate::ui::view::View;

const BUILDINGS: [Column<BuildingId>; 9] = [
    Column::new(
        "Building",
        160.0,
        Cell::Name(|facts, id| Some((facts.building_type(*id).to_owned(), Subject::Building(*id)))),
    ),
    Column::new(
        "Node",
        80.0,
        Cell::Name(|facts, id| {
            let node = facts.snapshot.buildings[*id].node;
            Some((facts.node(node).to_owned(), Subject::Node(node)))
        }),
    ),
    Column::new(
        "Level",
        42.0,
        Cell::Number(|_, id| Some(Measure::BuildingLevel(*id))),
    ),
    Column::new(
        "Makes",
        112.0,
        Cell::Name(|facts, id| {
            let good = product(facts, *id)?;
            let market = Subject::Market(facts.snapshot.buildings[*id].node, good);
            Some((facts.good(good).to_owned(), market))
        }),
    ),
    Column::new(
        "Output",
        52.0,
        Cell::Number(|facts, id| Some(Measure::Output(*id, product(facts, *id)?))),
    ),
    Column::new(
        "Workers",
        58.0,
        Cell::Number(|_, id| Some(Measure::Workers(*id))),
    ),
    Column::new(
        "Equipment",
        74.0,
        Cell::Number(|_, id| Some(Measure::EquipmentCondition(*id))),
    ),
    Column::new(
        "Method",
        160.0,
        Cell::Control(|ui, view, id| orders::method(ui, view, *id)),
    ),
    Column::new(
        "",
        60.0,
        Cell::Control(|ui, view, id| orders::expand(ui, view, *id)),
    ),
];

const PROJECTS: [Column<ProjectRow>; 6] = [
    Column::new(
        "Project",
        210.0,
        Cell::Name(|facts, row| Some((facts.work(row.work), Subject::Project(row.id)))),
    ),
    Column::new(
        "Node",
        90.0,
        Cell::Name(|facts, row| Some((facts.node(row.node).to_owned(), Subject::Node(row.node)))),
    ),
    Column::new(
        "State",
        140.0,
        Cell::Text(|facts, row| match facts.project_order(row.id) {
            Some(Order::Cancel) => "Cancelled".to_owned(),
            Some(Order::MoveTo(place)) => format!("Moves to place {}", place + 1),
            None => {
                let payer = match row.company {
                    Some(_) => ", by a company",
                    None if row.is_private => ", by owners",
                    None => "",
                };
                let state = if row.place == 0 { "Building" } else { "Queued" };
                format!("{state}{payer}")
            }
        }),
    ),
    Column::new(
        "Goods",
        65.0,
        Cell::Number(|_, row| Some(Measure::Materials(row.id))),
    ),
    Column::new(
        "Work",
        65.0,
        Cell::Number(|_, row| Some(Measure::Progress(row.id))),
    ),
    Column::new(
        "",
        140.0,
        Cell::Control(|ui, view, row| orders::project(ui, view, row.id)),
    ),
];

/// The good a building is known for: the first one its method lists.
fn product(facts: Facts<'_>, id: BuildingId) -> Option<defs::GoodId> {
    let method = facts.snapshot.buildings[id].method;
    let outputs = &facts.defs.methods[method].outputs;
    outputs.first().map(|output| output.good)
}

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    super::lower_half(ui, "construction", |ui| {
        ui.horizontal(|ui| {
            ui.strong("Construction");
            orders::construct(ui, view);
        });
        queue(ui, view);
    });
    let (facts, scope) = (view.facts, view.shell.scope);
    let ids = facts.snapshot.buildings.ids();
    let ids =
        ids.filter(|id| scope == Scope::World || facts.is_ours(facts.snapshot.buildings[*id].node));
    let rows = ids.collect();
    let subject = |id: &BuildingId| Some(Subject::Building(*id));
    table::show(ui, view, "buildings", &BUILDINGS, subject, rows);
}

/// Our construction queues.
pub fn queue(ui: &mut egui::Ui, view: &mut View<'_>) {
    let facts = view.facts;
    let rows = facts.snapshot.projects.iter().copied();
    let rows: Vec<_> = rows.filter(|row| facts.is_ours(row.node)).collect();
    if rows.is_empty() {
        crate::ui::empty_state(ui, "Nothing is being built.");
        return;
    }
    let subject = |row: &ProjectRow| Some(Subject::Project(row.id));
    table::show(ui, view, "projects", &PROJECTS, subject, rows);
}
