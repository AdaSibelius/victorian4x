//! How a number came about: every term, then the total.

use defs::{DesignStat, Figure, Measure, Parts, Term};
use egui::{RichText, Sides};

use crate::facts::blanks::Blank;
use crate::facts::drafts::Draft;
use crate::facts::numbers::{change, exact, stat_change, stat_exact};
use crate::ui::view::View;

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>, measure: Measure) {
    ui.label(view.facts.measure(measure));
    let Some(figure) = view.facts.figure(measure) else {
        ui.weak("There is no such number any more.");
        return;
    };
    let blank = view.facts.blank(measure);
    if let Some(blank) = blank {
        ui.label(blank.reason());
    }
    // Only a price is still of use then: it is where trade would begin.
    if blank.is_none_or(|blank| blank == Blank::Untraded) {
        terms(ui, view, measure, &figure);
    }
}

/// What others would answer to something that the player has not ordered yet.
pub fn show_answer(ui: &mut egui::Ui, view: &mut View<'_>, draft: Draft) {
    let Some((before, answer)) = view.facts.answer_to(draft) else {
        ui.weak("This is no longer possible.");
        return;
    };
    ui.label("Its answer: it agrees from 0 on");
    terms(ui, view, before, &answer);
}

/// `figure` is in the unit of `measure`, and what its terms lead to belongs to that.
fn terms(ui: &mut egui::Ui, view: &mut View<'_>, measure: Measure, figure: &Figure<'_>) {
    ui.heading(exact(measure, figure.value));
    for term in figure.terms.iter() {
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

/// Live derivation for an unsaved F9 designer draft stat or material cost.
pub fn show_draft(ui: &mut egui::Ui, view: &View<'_>, parts: Parts, stat: DesignStat) {
    ui.label(view.facts.design_stat_name(stat));
    let mut terms = Vec::new();
    let value = sim::explain_design(view.facts.defs, &parts, stat, Some(&mut terms));
    ui.heading(stat_exact(stat, value));
    for term in &terms {
        let mut name = view.facts.cause(term.cause);
        if let Some(factor) = term.factor {
            name.push_str(&format!("  × {factor:.3}"));
        }
        Sides::new().shrink_left().truncate().show(
            ui,
            |ui| ui.label(name),
            |ui| ui.monospace(stat_change(stat, term.amount)),
        );
    }
    ui.separator();
    let total: f64 = terms.iter().map(|term| term.amount).sum();
    Sides::new().show(
        ui,
        |ui| ui.label("Total"),
        |ui| ui.monospace(stat_exact(stat, total)),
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
            None => ui.label(name),
        },
        |ui| ui.monospace(change(measure, term.amount)),
    );
}
