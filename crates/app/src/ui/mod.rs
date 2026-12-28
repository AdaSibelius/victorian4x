//! Lays out the single-window shell. Panels edit [`ShellState`]; anything that would change the
//! simulation is returned as a [`Command`].

mod dock;
mod event_log;
mod inspector;
mod ledgers;
mod map_canvas;
mod orders;
mod shortcuts;
#[cfg(test)]
mod tests;
mod top_bar;
mod view;
mod watch_list;

use defs::Command;

use crate::facts::Facts;
use crate::shell::ShellState;
use view::View;

/// Fits every top-bar button in one row and leaves map visible with all panels open.
pub const MIN_WINDOW_SIZE: egui::Vec2 = egui::vec2(1280.0, 720.0);

/// Dark whatever the system setting (locked in DESIGN_INTENT), including the native title bar.
/// Scroll bars stay visible, because a table that is cut off must look like it goes on.
pub fn use_theme(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|style| style.spacing.scroll = egui::style::ScrollStyle::thin());
    ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(egui::SystemTheme::Dark));
}

pub fn show(ctx: &egui::Context, shell: &mut ShellState, facts: Facts<'_>) -> Vec<Command> {
    puffin::profile_function!();
    let mut commands = Vec::new();
    // Before any widget, so a focused button does not also react to Space.
    shortcuts::handle(ctx, shell, &mut commands);

    // Order decides layout: earlier panels claim the outer edges, the map takes what is left.
    top_bar::show(ctx, shell, facts.snapshot, &mut commands);
    event_log::show(ctx, shell, facts.snapshot);
    let mut view = View {
        facts,
        shell,
        commands: &mut commands,
    };
    watch_list::show(ctx, &mut view);
    inspector::show(ctx, &mut view);
    dock::show(ctx, &mut view);
    map_canvas::show(ctx, shell);
    commands
}

/// Centered text for a panel that has nothing to show yet.
fn empty_state(ui: &mut egui::Ui, text: &str) {
    ui.centered_and_justified(|ui| ui.weak(text));
}
