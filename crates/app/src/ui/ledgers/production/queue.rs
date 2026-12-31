//! The construction queues on F4.

use defs::{Measure, ProjectRow};

use crate::facts::Order;
use crate::selection::Subject;
use crate::ui::ledgers::table::{self, widths, Cell, Column};
use crate::ui::orders;
use crate::ui::view::View;

const PROJECTS: [Column<ProjectRow>; 6] = [
    Column::new(
        "Project",
        210.0,
        Cell::Name(|facts, row| Some((facts.work(row.work), Subject::Project(row.id)))),
    ),
    Column::new(
        "Place",
        widths::PLACE,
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
        widths::FILLED,
        Cell::Number(|_, row| Some(Measure::Materials(row.id))),
    ),
    Column::new(
        "Work",
        widths::FILLED,
        Cell::Number(|_, row| Some(Measure::Progress(row.id))),
    ),
    Column::new(
        "",
        140.0,
        Cell::Control(|ui, view, row| orders::project(ui, view, row.id)),
    ),
];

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
