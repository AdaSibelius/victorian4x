//! The numbers of a subject and what can be done with it.

use defs::{Measure, Rate};
use egui::Sides;

use crate::selection::Subject;
use crate::ui::view::View;
use crate::ui::{orders, rates};

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>, subject: Subject) {
    actions(ui, view, subject);
    let figures = &view.facts.snapshot.figures;
    let player = view.facts.player();
    for measure in figures.keys().copied() {
        // The Treasury screen lists tariffs by country and good.
        let hidden = match measure {
            Measure::TariffRate { .. } | Measure::AverageTariff(..) => true,
            // The Diplomacy screen lists what can be demanded.
            Measure::DemandCost { .. } => true,
            // What two others think of each other matters to them.
            Measure::PactAcceptance {
                country: a,
                partner: b,
                ..
            }
            | Measure::BlocWish {
                country: a,
                partner: b,
                ..
            }
            | Measure::Submission {
                country: a,
                target: b,
            } => player != Some(a) && player != Some(b),
            Measure::Clout(country, _)
            | Measure::Approval(country, _)
            | Measure::GroupRealWage(country, _)
            | Measure::GroupLiving(country, _)
            | Measure::TechProgress(country, _) => player.is_some_and(|p| p != country),
            _ => false,
        };
        if Subject::of(measure) == subject && !hidden {
            let name = view.facts.measure(measure);
            Sides::new().shrink_left().truncate().show(
                ui,
                |ui| ui.label(name),
                |ui| view.number(ui, measure),
            );
        }
    }
}

fn actions(ui: &mut egui::Ui, view: &mut View<'_>, subject: Subject) {
    match subject {
        Subject::Node(id) if view.facts.is_ours(id) => {
            ui.menu_button("Construct here…", |ui| orders::construct_at(ui, view, id));
        }
        Subject::Building(id) => {
            ui.horizontal(|ui| {
                orders::expand(ui, view, id);
                orders::method(ui, view, id);
            });
        }
        Subject::Project(id) => {
            ui.horizontal(|ui| orders::project(ui, view, id));
        }
        Subject::Link(id) => {
            ui.horizontal(|ui| {
                orders::upgrade(ui, view, id);
                ui.label("Carries first");
                orders::priority(ui, view, id);
            });
        }
        Subject::Company(id) if view.facts.may_have_charter(id) => {
            ui.horizontal(|ui| {
                ui.label("Charter");
                orders::charter(ui, view, id);
            });
        }
        Subject::Country(id) if view.facts.player() == Some(id) => {
            ui.horizontal(|ui| {
                ui.label("Set income tax");
                rates::rate(ui, view, id, Rate::IncomeTax);
            });
        }
        _ => {}
    }
}
