//! Collapsible Watch List (left) and Inspector drawer (right).

use crate::shell::ShellState;

pub fn watch_list(ctx: &egui::Context, shell: &ShellState) {
    puffin::profile_function!();
    egui::SidePanel::left("watch_list")
        .default_width(200.0)
        .width_range(160.0..=360.0)
        .show_animated(ctx, shell.watch_list_open, |ui| {
            ui.add_space(4.0);
            ui.heading("Watch List");
            ui.separator();
            super::empty_state(ui, "Nothing pinned.");
        });
}

pub fn inspector(ctx: &egui::Context, shell: &mut ShellState) {
    puffin::profile_function!();
    egui::SidePanel::right("inspector")
        .default_width(300.0)
        .width_range(240.0..=480.0)
        .show_animated(ctx, shell.inspector_open, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.heading("Inspector");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Close").on_hover_text("Esc").clicked() {
                        shell.inspector_open = false;
                    }
                });
            });
            ui.separator();
            super::empty_state(ui, "Nothing selected.");
        });
}
