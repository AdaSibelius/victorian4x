//! The upper part of F8: what a government decides about its budget, and its bonds.

use defs::{CountryId, Measure, Rate, WorldCommand};
use egui::{Button, DragValue, Grid, RichText};

use super::table::{self, Cell, Column};
use crate::facts::credit::NoCredit;
use crate::facts::names::rate_name;
use crate::selection::Subject;
use crate::ui::rates;
use crate::ui::view::View;

/// In rows of two.
const RATES: [Rate; 10] = [
    Rate::IncomeTax,
    Rate::PortDues,
    Rate::LandTax,
    Rate::PoorRelief,
    Rate::Comforts,
    Rate::Schools,
    Rate::Necessities,
    Rate::PriceGoal,
    Rate::ProfitTax,
    Rate::Subsidy,
];

/// Pounds in the field for bonds before the player changes it.
const USUAL_DEAL: u32 = 10_000;

pub fn decisions(ui: &mut egui::Ui, view: &mut View<'_>, country: CountryId) {
    automation(ui, view, country);
    Grid::new("rates").spacing([10.0, 3.0]).show(ui, |ui| {
        for pair in RATES.chunks(2) {
            for rate in pair {
                ui.label(rate_name(*rate)).on_hover_text(purpose(*rate));
                view.number(ui, Measure::Rate(country, *rate));
                rates::rate(ui, view, country, *rate);
            }
            ui.end_row();
        }
    });
}

fn automation(ui: &mut egui::Ui, view: &mut View<'_>, country: CountryId) {
    // A rate chosen by hand on the same day also turns it off.
    let ordered = view.facts.ordered(|command| match command {
        WorldCommand::AutomateRates { country: c, on } if *c == country => Some(*on),
        WorldCommand::SetRate { country: c, .. } if *c == country => Some(false),
        _ => None,
    });
    let mut on = ordered.unwrap_or(view.facts.snapshot.automated[country]);
    let hover = "Once a month it moves one tax by a step, toward a debt of about a year of \
                 revenue. Setting a rate by hand turns this off.";
    let checkbox = ui.checkbox(&mut on, "The Treasury sets the rates");
    if checkbox.on_hover_text(hover).changed() {
        view.order(WorldCommand::AutomateRates { country, on });
    }
}

fn purpose(rate: Rate) -> &'static str {
    match rate {
        Rate::IncomeTax => "Share of all incomes. The law on taxation limits it",
        Rate::LandTax => "Share of what plots yield, paid by landlords and those who live on them",
        Rate::Comforts => "Added to the price of all that people buy beyond their basic needs",
        Rate::Necessities => "Added to the price of basic needs, so the poor pay it too",
        Rate::PortDues => "For each ton that a ship loads or lands. It makes sea freight dearer",
        Rate::PoorRelief => "Share of the basic needs of people without a living",
        Rate::Schools => "Teachers for every 1,000 people. They help people learn other trades",
        Rate::ProfitTax => "Share of what businesses pass on to their owners. It slows investment",
        Rate::Subsidy => "Share of the cost of what companies build that the state pays",
        Rate::PriceGoal => "How much prices are to rise in a year. The bank lends notes for it",
    }
}

#[derive(Clone, Copy)]
struct Bonds {
    country: CountryId,
    lender: CountryId,
}

const BONDS: [Column<Bonds>; 4] = [
    Column::new(
        "Lent by people in",
        130.0,
        Cell::Name(|facts, row| {
            let lender = Subject::Country(row.lender);
            Some((facts.subject(lender), lender))
        }),
    ),
    Column::new(
        "Interest",
        70.0,
        Cell::Number(|_, row| {
            let Bonds { country, lender } = *row;
            Some(Measure::BondInterest { country, lender })
        }),
    ),
    Column::new(
        "Owed",
        90.0,
        Cell::Number(|_, row| {
            let Bonds { country, lender } = *row;
            Some(Measure::Bonds { country, lender })
        }),
    ),
    Column::new(
        "Interest a year",
        110.0,
        Cell::Number(|_, row| {
            let Bonds { country, lender } = *row;
            Some(Measure::BondCost { country, lender })
        }),
    ),
];

/// For the numbers at the top, since the bonds are far below.
pub fn bankruptcy(ui: &mut egui::Ui, view: &View<'_>, country: CountryId) {
    let why = view.facts.no_credit(country);
    if let Some(why @ NoCredit::Bankrupt { since, .. }) = why {
        ui.vertical(|ui| {
            warn(ui, format!("Bankrupt since {since}"));
            warn(ui, view.facts.nobody_lends(why));
        });
    }
}

fn warn(ui: &mut egui::Ui, text: String) {
    let amber = ui.visuals().warn_fg_color;
    ui.label(RichText::new(text).color(amber));
}

pub fn bonds(ui: &mut egui::Ui, view: &mut View<'_>, country: CountryId) {
    ui.horizontal(|ui| {
        ui.strong("Bonds");
        match view.facts.no_credit(country) {
            Some(why) => warn(ui, view.facts.nobody_lends(why)),
            None => {
                ui.weak("Lenders ask for");
                view.number(ui, Measure::InterestAsked(country));
            }
        }
        deals(ui, view, country);
    });
    let lenders = view.facts.snapshot.lenders[country].iter();
    let rows: Vec<_> = lenders.map(|&lender| Bonds { country, lender }).collect();
    if rows.is_empty() {
        ui.weak("The state owes nothing.");
        return;
    }
    let subject = |row: &Bonds| Some(Subject::Country(row.lender));
    table::in_full(ui, rows.len(), |ui| {
        table::show(ui, view, "bonds", &BONDS, subject, rows);
    });
}

/// The amount stays in the field, so that it can be used again.
fn deals(ui: &mut egui::Ui, view: &mut View<'_>, country: CountryId) {
    let amount_id = ui.id().with("deal");
    let mut pounds: u32 = ui.data(|data| data.get_temp(amount_id).unwrap_or(USUAL_DEAL));
    let field = DragValue::new(&mut pounds)
        .range(1..=10_000_000)
        .speed(100)
        .prefix("£");
    ui.add(field).on_hover_text("Drag, or click to type");
    ui.data_mut(|data| data.insert_temp(amount_id, pounds));
    let hover = "Sell bonds to owners at home first, then abroad, as far as they have savings";
    let has_credit = view.facts.no_credit(country).is_none();
    let borrow = ui.add_enabled(has_credit, Button::new("Borrow"));
    let borrow = borrow.on_disabled_hover_text("Nobody lends to us now");
    if borrow.on_hover_text(hover).clicked() {
        view.order(WorldCommand::Borrow { country, pounds });
    }
    let hover = "Buy back bonds of all lenders alike. The state also does so by itself while its \
                 treasury holds much more than its reserve";
    if ui.button("Repay").on_hover_text(hover).clicked() {
        view.order(WorldCommand::Repay { country, pounds });
    }
}
