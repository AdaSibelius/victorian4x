//! F9: Aurora-style Ship & Army Designer, Yard Queues, and Fleets & Armies.

mod designer_panel;
mod formations_panel;
mod mission;
mod yards_panel;

use egui::UiBuilder;

use crate::ui::view::View;

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    super::lower_half(ui, "forces_formations", |ui| {
        ui.strong("Fleets & Armies");
        formations_panel::show(ui, view);
    });

    // Columns reach down to the edge of their `Ui`. Without one of their own that would be the
    // edge of the lower half, where they would take its clicks.
    let upper_half = UiBuilder::new().max_rect(ui.available_rect_before_wrap());
    ui.scope_builder(upper_half, |ui| {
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
    });
}
