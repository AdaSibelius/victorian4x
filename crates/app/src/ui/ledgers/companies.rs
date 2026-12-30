//! F2: companies, what they earn, and how much of a market they have.

use defs::{CompanyId, Measure};

use super::table::{self, Cell, Column};
use crate::selection::Subject;
use crate::shell::Scope;
use crate::ui::orders;
use crate::ui::view::View;

const COLUMNS: [Column<CompanyId>; 9] = [
    Column::new(
        "Company",
        210.0,
        Cell::Name(|facts, id| Some((facts.company(*id), Subject::Company(*id)))),
    ),
    Column::new(
        "Industry",
        100.0,
        Cell::Text(|facts, id| {
            let industry = facts.snapshot.companies[*id].industry;
            facts.industry(industry).to_owned()
        }),
    ),
    Column::new(
        "Sites",
        42.0,
        Cell::Number(|_, id| Some(Measure::Sites(*id))),
    ),
    Column::new(
        "Cash",
        72.0,
        Cell::Number(|_, id| Some(Measure::CompanyCash(*id))),
    ),
    Column::new(
        "Profit",
        64.0,
        Cell::Number(|_, id| Some(Measure::CompanyProfit(*id))),
    ),
    Column::new(
        "Tax",
        56.0,
        Cell::Number(|_, id| Some(Measure::CompanyTax(*id))),
    ),
    Column::new(
        "Market share",
        90.0,
        Cell::Number(|facts, id| {
            let good = facts.snapshot.companies[*id].main_good?;
            Some(Measure::MarketShare(*id, good))
        }),
    ),
    Column::new(
        "Held back",
        74.0,
        Cell::Number(|facts, id| {
            let good = facts.snapshot.companies[*id].main_good?;
            Some(Measure::HeldBack(*id, good))
        }),
    ),
    Column::new(
        "Charter",
        140.0,
        Cell::Control(|ui, view, id| orders::charter(ui, view, *id)),
    ),
];

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    let (facts, scope) = (view.facts, view.shell.scope);
    let companies = &facts.snapshot.companies;
    let ids = companies.ids().filter(|id| {
        companies[*id].is_open && (scope == Scope::World || facts.is_our_company(*id))
    });
    let rows = ids.collect();
    let subject = |id: &CompanyId| Some(Subject::Company(*id));
    table::show(ui, view, "companies", &COLUMNS, subject, rows);
}
