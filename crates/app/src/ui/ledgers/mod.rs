//! The management screens. Each lists rows of the snapshot in virtualized tables.

mod alerts;
mod budget_panel;
mod cabinet;
mod companies;
mod diplomacy;
mod forces;
mod grouped;
mod kept;
mod listing;
mod logistics;
mod markets;
mod panels;
mod politics;
mod population;
mod production;
mod research;
mod table;
mod treasury;

use super::view::View;
use crate::shell::Screen;

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>, screen: Screen) {
    match screen {
        Screen::Cabinet => cabinet::show(ui, view),
        Screen::Companies => listing::show::<companies::Companies>(ui, view),
        Screen::Markets => listing::show::<markets::Markets>(ui, view),
        Screen::Production => production::show(ui, view),
        Screen::Logistics => listing::show::<logistics::Links>(ui, view),
        Screen::Population => population::show(ui, view),
        Screen::Politics => politics::show(ui, view),
        Screen::Treasury => treasury::show(ui, view),
        Screen::Forces => forces::show(ui, view),
        Screen::Research => research::show(ui, view),
        Screen::Diplomacy => diplomacy::show(ui, view),
    }
}

/// Numbers in a row, each below its name.
fn numbers(ui: &mut egui::Ui, view: &mut View<'_>, measures: &[(&str, defs::Measure)]) {
    ui.horizontal(|ui| {
        for (name, measure) in measures {
            ui.vertical(|ui| {
                ui.weak(*name);
                view.number(ui, *measure);
            });
            ui.add_space(12.0);
        }
    });
}

/// A second table under the main one, with a movable edge between them.
fn lower_half(ui: &mut egui::Ui, id: &str, add: impl FnOnce(&mut egui::Ui)) {
    lower_part(ui, id, 0.4, add);
}

/// The same, with a share of the height to start with.
fn lower_part(ui: &mut egui::Ui, id: &str, share: f32, add: impl FnOnce(&mut egui::Ui)) {
    let height = ui.available_height();
    egui::TopBottomPanel::bottom(egui::Id::new(id))
        .frame(egui::Frame::new().inner_margin(egui::Margin::symmetric(0, 4)))
        .resizable(true)
        .default_height(height * share)
        .height_range(height * 0.2..=height * 0.7)
        .show_inside(ui, add);
}
