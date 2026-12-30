//! F1: how the country is doing, what needs attention, and what is being built.

use defs::Measure;

use super::production;
use crate::selection::Subject;
use crate::ui::view::View;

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
        ("Debt", Measure::Debt(country)),
        ("Population", Measure::Population(country)),
        ("Living std", Measure::AverageStandardOfLiving(country)),
        ("No living", Measure::NationalUnemployment(country)),
    ];
    super::numbers(ui, view, &summary);
    ui.separator();

    super::lower_half(ui, "construction_queue", |ui| {
        ui.strong("Construction");
        production::queue(ui, view);
    });
    super::alerts::show(ui, view);
}
