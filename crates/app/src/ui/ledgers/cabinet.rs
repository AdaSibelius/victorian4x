//! F1: how the country is doing, what needs attention, and what is being built.

use defs::Measure;

use super::production;
use super::table::{self, Cell, Column};
use crate::alerts::{alerts, Alert};
use crate::selection::Subject;
use crate::ui::view::View;

const ALERTS: [Column<Alert>; 5] = [
    Column::new("Alert", 110.0, Cell::Text(|_, alert| alert.kind.to_owned())),
    Column::new(
        "Where",
        210.0,
        Cell::Name(|facts, alert| {
            let subject = Subject::of(alert.measure);
            Some((facts.subject(subject), subject))
        }),
    ),
    Column::new(
        "Because of",
        190.0,
        Cell::Text(|facts, alert| facts.measure(alert.measure)),
    ),
    Column::new("Value", 75.0, Cell::Number(|_, alert| Some(alert.measure))),
    Column::new(
        "",
        90.0,
        Cell::Control(|ui, view, alert| {
            let open = ui.button(alert.screen.label());
            if open.on_hover_text(alert.screen.title()).clicked() {
                view.shell.docked = Some(alert.screen);
                view.shell.select(alert.measure);
            }
        }),
    ),
];

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    let Some(country) = view.facts.player() else {
        crate::ui::empty_state(ui, "Nobody governs here.");
        return;
    };
    ui.horizontal(|ui| {
        view.name(ui, view.facts.country(country), Subject::Country(country));
    });
    let summary = [
        ("Treasury", Measure::Treasury(country)),
        ("Net this week", Measure::WeekNet(country)),
        ("Credit left", Measure::CreditLeft(country)),
        ("Population", Measure::Population(country)),
        ("Living std", Measure::AverageStandardOfLiving(country)),
        ("Unemployed", Measure::NationalUnemployment(country)),
    ];
    super::numbers(ui, view, &summary);
    ui.separator();

    super::lower_half(ui, "construction_queue", |ui| {
        ui.strong("Construction");
        production::queue(ui, view);
    });
    let rows = alerts(view.facts);
    if rows.is_empty() {
        crate::ui::empty_state(ui, "Nothing needs your attention.");
        return;
    }
    let subject = |alert: &Alert| Some(Subject::of(alert.measure));
    table::show(ui, view, "alerts", &ALERTS, subject, rows);
}
