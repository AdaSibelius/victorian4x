//! F8: income and spending, taxes and tariffs, and debt.

use defs::{CountryId, GoodId, Measure, Posting};

use super::table::{self, Cell, Column};
use crate::facts::names::posting_name;
use crate::facts::Facts;
use crate::selection::Subject;
use crate::ui::orders;
use crate::ui::view::View;

/// `None` is the bottom line.
#[derive(Clone, Copy)]
struct Line(Option<Posting>);

const LEDGER: [Column<Line>; 3] = [
    Column::new(
        "Income and spending",
        180.0,
        Cell::Text(|_, line| line.0.map_or("Net", posting_name).to_owned()),
    ),
    Column::new(
        "This week",
        100.0,
        Cell::Number(|facts, line| {
            let country = facts.player()?;
            Some(match line.0 {
                Some(posting) => Measure::WeekPosted(country, posting),
                None => Measure::WeekNet(country),
            })
        }),
    ),
    Column::new(
        "52 weeks",
        110.0,
        Cell::Number(|facts, line| {
            let country = facts.player()?;
            Some(match line.0 {
                Some(posting) => Measure::YearPosted(country, posting),
                None => Measure::YearNet(country),
            })
        }),
    ),
];

#[derive(Clone, Copy)]
struct Tariff {
    partner: CountryId,
    good: GoodId,
}

const TARIFFS: [Column<Tariff>; 4] = [
    Column::new(
        "Imports of",
        120.0,
        Cell::Name(|facts, row| {
            let good = Subject::Good(row.good);
            Some((facts.subject(good), good))
        }),
    ),
    Column::new(
        "From",
        100.0,
        Cell::Name(|facts, row| {
            let partner = Subject::Country(row.partner);
            Some((facts.subject(partner), partner))
        }),
    ),
    Column::new("Tariff", 70.0, Cell::Number(rate_of)),
    Column::new(
        "Change to",
        90.0,
        Cell::Control(|ui, view, row| orders::tariff(ui, view, row.partner, row.good)),
    ),
];

fn rate_of(facts: Facts<'_>, row: &Tariff) -> Option<Measure> {
    Some(Measure::TariffRate {
        importer: facts.player()?,
        partner: row.partner,
        good: row.good,
    })
}

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    let Some(country) = view.facts.player() else {
        crate::ui::empty_state(ui, "Nobody governs here.");
        return;
    };
    let balance = [
        ("Treasury", Measure::Treasury(country)),
        ("Debt", Measure::Debt(country)),
        ("Credit limit", Measure::CreditLimit(country)),
        ("Credit left", Measure::CreditLeft(country)),
    ];
    super::numbers(ui, view, &balance);
    ui.weak("There are no bonds yet: a state simply borrows up to its credit limit.");
    ui.horizontal(|ui| {
        ui.label("Income tax");
        view.number(ui, Measure::IncomeTax(country));
        ui.label("change to");
        orders::income_tax(ui, view, country);
    });
    ui.separator();

    super::lower_half(ui, "tariffs", |ui| {
        ui.strong("Tariffs");
        let countries = view.facts.defs.scenario.countries.ids();
        let partners = countries.filter(|partner| *partner != country);
        let goods = &view.facts.defs.goods;
        let rows = partners
            .flat_map(|partner| goods.ids().map(move |good| Tariff { partner, good }))
            .collect();
        let subject = |row: &Tariff| Some(Subject::Good(row.good));
        table::show(ui, view, "tariffs", &TARIFFS, subject, rows);
    });
    let lines = Posting::ALL.into_iter().map(Some).chain([None]);
    let rows: Vec<_> = lines.map(Line).collect();
    // All lines are about the same country, so none of them stands for it.
    table::show(ui, view, "ledger", &LEDGER, |_| None, rows);
}
