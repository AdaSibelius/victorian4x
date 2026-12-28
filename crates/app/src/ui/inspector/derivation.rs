//! How a number came about: every term, then the total.

use defs::{Measure, Term};
use egui::{RichText, Sides};

use crate::facts::numbers::{change, exact};
use crate::ui::view::View;

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>, measure: Measure) {
    ui.label(view.facts.measure(measure));
    let Some(figure) = view.facts.figure(measure) else {
        ui.weak("There is no such number any more.");
        return;
    };
    ui.heading(exact(measure, figure.value));
    for term in &figure.terms {
        line(ui, view, measure, term);
    }
    ui.separator();
    let total = figure.terms.iter().map(|term| term.amount).sum();
    Sides::new().show(
        ui,
        |ui| ui.label("Total"),
        |ui| ui.monospace(exact(measure, total)),
    );
}

fn line(ui: &mut egui::Ui, view: &mut View<'_>, measure: Measure, term: &Term) {
    let mut name = view.facts.cause(term.cause);
    if let Some(factor) = term.factor {
        name.push_str(&format!("  × {factor:.3}"));
    }
    Sides::new().shrink_left().truncate().show(
        ui,
        |ui| match view.facts.behind(measure, term.cause) {
            Some(behind) => view.link_to(ui, RichText::new(name), behind),
            None => {
                ui.label(name);
            }
        },
        |ui| ui.monospace(change(measure, term.amount)),
    );
}
