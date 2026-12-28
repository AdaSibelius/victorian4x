//! Docked split-pane that holds one management screen beside or below the map.

use crate::shell::{DockSide, Screen, ShellState};

/// The pane may take at most this share of the space, so the map always stays visible.
const MAX_SHARE: f32 = 0.6;

pub fn show(ctx: &egui::Context, shell: &mut ShellState) {
    puffin::profile_function!();
    let Some(screen) = shell.docked else {
        return;
    };
    let available = ctx.available_rect().size() * MAX_SHARE;
    match shell.dock_side {
        DockSide::Beside => {
            egui::SidePanel::right("dock_beside")
                .default_width(560.0)
                .width_range(available.x.min(320.0)..=available.x)
                .show(ctx, |ui| contents(ui, shell, screen));
        }
        DockSide::Below => {
            egui::TopBottomPanel::bottom("dock_below")
                .resizable(true)
                .default_height(320.0)
                .height_range(available.y.min(160.0)..=available.y)
                .show(ctx, |ui| contents(ui, shell, screen));
        }
    }
}

fn contents(ui: &mut egui::Ui, shell: &mut ShellState, screen: Screen) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.heading(screen.title());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("Close").on_hover_text("Map Focus (F2)").clicked() {
                shell.docked = None;
            }
            ui.selectable_value(&mut shell.dock_side, DockSide::Below, "Below");
            ui.selectable_value(&mut shell.dock_side, DockSide::Beside, "Beside");
        });
    });
    ui.separator();
    super::empty_state(ui, "This screen has no data yet.");
}
