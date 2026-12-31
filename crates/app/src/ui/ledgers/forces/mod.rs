//! F9: the designer of ships and armies, the queues of the yards, and all fleets and armies.

mod designer_panel;
mod formations_panel;
mod mission;
mod saved_designs;
mod yards_panel;

use super::panels::halves;
use crate::ui::view::View;

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    super::lower_half(ui, "forces_formations", |ui| {
        ui.strong("Fleets and armies");
        formations_panel::show(ui, view);
    });
    halves(ui, view, designer_panel::show, |ui, view| {
        saved_designs::show(ui, view);
        ui.separator();
        yards_panel::show(ui, view);
    });
}
