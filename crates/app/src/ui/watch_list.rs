//! What the player pinned, on the left.

use crate::selection::Selection;
use crate::ui::view::View;

pub fn show(ctx: &egui::Context, view: &mut View<'_>) {
    puffin::profile_function!();
    egui::SidePanel::left("watch_list")
        .default_width(240.0)
        .width_range(160.0..=360.0)
        .show_animated(ctx, view.shell.watch_list_open, |ui| {
            ui.add_space(4.0);
            ui.heading("Watch list");
            ui.separator();
            if view.shell.pins.is_empty() {
                super::empty_state(ui, "Pin something in the Inspector.");
                return;
            }
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| {
                    for pin in view.shell.pins.clone() {
                        row(ui, view, pin);
                    }
                });
        });
}

fn row(ui: &mut egui::Ui, view: &mut View<'_>, pin: Selection) {
    ui.horizontal(|ui| {
        if ui.small_button("✖").on_hover_text("Unpin").clicked() {
            view.shell.toggle_pin(pin);
        }
        ui.vertical(|ui| {
            view.name(ui, view.facts.subject(pin.subject), pin.subject);
            if let Some(measure) = pin.measure {
                ui.horizontal(|ui| {
                    ui.weak(view.facts.measure(measure));
                    view.number(ui, measure);
                });
            }
        });
    });
    ui.separator();
}
