//! F3: every good at every node.

use defs::{MarketRow, Measure};

use super::table::{self, Cell, Column};
use crate::selection::Subject;
use crate::shell::Scope;
use crate::ui::view::View;

const COLUMNS: [Column<MarketRow>; 9] = [
    Column::new(
        "Good",
        108.0,
        Cell::Name(|facts, row| Some((facts.good(row.good).to_owned(), subject(row)))),
    ),
    Column::new(
        "Node",
        80.0,
        Cell::Name(|facts, row| Some((facts.node(row.node).to_owned(), Subject::Node(row.node)))),
    ),
    Column::new(
        "Price",
        64.0,
        Cell::Number(|_, row| Some(Measure::Price(row.node, row.good))),
    ),
    Column::new(
        "vs normal",
        58.0,
        Cell::Number(|_, row| Some(Measure::PriceOverNormal(row.node, row.good))),
    ),
    Column::new(
        "Supply",
        56.0,
        Cell::Number(|_, row| Some(Measure::Supply(row.node, row.good))),
    ),
    Column::new(
        "Demand",
        62.0,
        Cell::Number(|_, row| Some(Measure::Demand(row.node, row.good))),
    ),
    Column::new(
        "Stock",
        52.0,
        Cell::Number(|_, row| Some(Measure::Stock(row.node, row.good))),
    ),
    Column::new(
        "Net flow",
        64.0,
        Cell::Number(|_, row| Some(Measure::NetFlow(row.node, row.good))),
    ),
    Column::new(
        "Top supplier",
        250.0,
        Cell::Name(|facts, row| {
            let supplier = row.top_supplier?;
            Some((facts.building(supplier), Subject::Building(supplier)))
        }),
    ),
];

fn subject(row: &MarketRow) -> Subject {
    Subject::Market(row.node, row.good)
}

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    let (facts, scope) = (view.facts, view.shell.scope);
    let rows = facts.snapshot.markets.iter().copied();
    let rows = rows.filter(|row| scope == Scope::World || facts.is_ours(row.node));
    let rows = rows.collect();
    table::show(
        ui,
        view,
        "markets",
        &COLUMNS,
        |row| Some(subject(row)),
        rows,
    );
}
