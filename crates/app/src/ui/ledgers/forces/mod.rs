//! F9: Aurora-style Ship & Army Designer, Yard Queues, and Fleets & Armies.

mod designer_panel;
mod formations_panel;
mod yards_panel;

use crate::ui::view::View;

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    super::lower_half(ui, "forces_formations", |ui| {
        ui.strong("Fleets & Armies");
        formations_panel::show(ui, view);
    });

    ui.columns(2, |cols| {
        egui::ScrollArea::vertical()
            .id_salt("f9_designer_scroll")
            .auto_shrink(false)
            .show(&mut cols[0], |ui| {
                designer_panel::show(ui, view);
            });
        egui::ScrollArea::vertical()
            .id_salt("f9_yards_scroll")
            .auto_shrink(false)
            .show(&mut cols[1], |ui| {
                yards_panel::show(ui, view);
            });
    });
}
