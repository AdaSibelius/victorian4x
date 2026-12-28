//! Lays out the single-window shell. Panels edit [`ShellState`]; anything that would change the
//! simulation is returned as a [`Command`].

mod dock;
mod event_log;
mod map_canvas;
mod shortcuts;
mod side_panels;
#[cfg(test)]
mod tests;
mod top_bar;

use defs::{Command, Snapshot};

use crate::shell::ShellState;

/// Fits every top-bar button in one row and leaves map visible with all panels open.
pub const MIN_WINDOW_SIZE: egui::Vec2 = egui::vec2(1280.0, 720.0);

/// Dark whatever the system setting (locked in DESIGN_INTENT), including the native title bar.
pub fn use_dark_theme(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(egui::SystemTheme::Dark));
}

pub fn show(ctx: &egui::Context, shell: &mut ShellState, snapshot: &Snapshot) -> Vec<Command> {
    puffin::profile_function!();
    let mut commands = Vec::new();
    // Before any widget, so a focused button does not also react to Space.
    shortcuts::handle(ctx, shell, &mut commands);

    // Order decides layout: earlier panels claim the outer edges, the map takes what is left.
    top_bar::show(ctx, shell, snapshot, &mut commands);
    event_log::show(ctx, shell, snapshot);
    side_panels::watch_list(ctx, shell);
    side_panels::inspector(ctx, shell);
    dock::show(ctx, shell);
    map_canvas::show(ctx, shell);
    commands
}

/// Centered text for a panel that has nothing to show yet.
fn empty_state(ui: &mut egui::Ui, text: &str) {
    ui.centered_and_justified(|ui| ui.weak(text));
}
