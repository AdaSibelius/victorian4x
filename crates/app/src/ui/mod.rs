//! Lays out the single-window shell. Panels edit [`ShellState`]; anything that would change the
//! simulation is returned as a [`Command`].

mod dock;
mod event_log;
mod files;
mod inspector;
mod ledgers;
pub mod map;
mod orders;
pub mod palette;
mod rates;
mod rows;
mod shortcuts;
mod start;
#[cfg(test)]
mod tests;
mod top_bar;
mod view;
mod watch_list;

use defs::Command;
use egui::{Color32, Stroke, TextEdit, TextStyle};

use crate::facts::Facts;
use crate::shell::ShellState;
pub use start::show as show_start;
use view::View;

/// The top bar takes two rows in it, and the map stays visible with all panels open.
pub const MIN_WINDOW_SIZE: egui::Vec2 = egui::vec2(1280.0, 720.0);

/// Dark whatever the system setting (locked in DESIGN_INTENT), including the native title bar.
/// Scroll bars stay visible, because a table that is cut off must look like it goes on.
pub fn use_theme(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|style| {
        style.spacing.scroll = egui::style::ScrollStyle::thin();
        style.spacing.item_spacing = egui::vec2(7.0, 5.0);
        let visuals = &mut style.visuals;
        visuals.extreme_bg_color = Color32::from_rgb(13, 17, 23);
        visuals.panel_fill = Color32::from_rgb(20, 25, 34);
        visuals.faint_bg_color = Color32::from_rgb(26, 32, 43);
        visuals.window_fill = Color32::from_rgb(22, 27, 36);
        visuals.window_stroke = Stroke::new(1.0_f32, Color32::from_rgb(56, 66, 82));
        visuals.widgets.noninteractive.bg_stroke =
            Stroke::new(1.0_f32, Color32::from_rgb(44, 52, 66));
        visuals.hyperlink_color = Color32::from_rgb(112, 184, 255);
        visuals.warn_fg_color = Color32::from_rgb(244, 186, 82);
        visuals.error_fg_color = Color32::from_rgb(242, 102, 102);
    });
    ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(egui::SystemTheme::Dark));
}

/// Larger text and buttons, for screens and dialogs that are no table of the campaign.
fn use_roomy_style(ui: &mut egui::Ui) {
    let style = ui.style_mut();
    for text in [TextStyle::Body, TextStyle::Button, TextStyle::Monospace] {
        if let Some(font) = style.text_styles.get_mut(&text) {
            font.size = 14.0;
        }
    }
    style.spacing.button_padding = egui::vec2(9.0, 3.0);
    style.spacing.interact_size.y = 24.0;
    style.visuals.widgets.noninteractive.fg_stroke.color = Color32::from_rgb(195, 200, 208);
}

/// A text field with an edge, so that it is seen before it is used.
fn field(ui: &mut egui::Ui, edit: TextEdit<'_>) -> egui::Response {
    ui.scope(|ui| {
        let visuals = ui.visuals_mut();
        visuals.widgets.inactive.bg_stroke = visuals.window_stroke;
        ui.add(edit.margin(egui::vec2(8.0, 4.0)))
    })
    .inner
}

pub fn show(ctx: &egui::Context, shell: &mut ShellState, facts: Facts<'_>) -> Vec<Command> {
    puffin::profile_function!();
    let mut commands = Vec::new();
    // Before any widget, so a focused button does not also react to Space.
    shortcuts::handle(ctx, shell, &mut commands);
    shell.problems.observe(facts);

    let mut view = View {
        facts,
        shell,
        commands: &mut commands,
    };
    // Order decides layout: earlier panels claim the outer edges, the map takes what is left.
    top_bar::show(ctx, &mut view);
    event_log::show(ctx, &mut view);
    watch_list::show(ctx, &mut view);
    inspector::show(ctx, &mut view);
    dock::show(ctx, &mut view);
    map::show(ctx, &mut view);
    let map = ctx.available_rect();
    files::notices(ctx, &mut view.shell.files, map, view.commands);
    palette::show(ctx, &mut view);
    files::dialogs(ctx, &mut shell.files, Some(facts));
    commands
}

/// For the screens of a country when nobody plays one.
fn nobody_governs(ui: &mut egui::Ui) {
    empty_state(ui, "Nobody governs here.");
}

/// Centered text for a panel that has nothing to show yet.
fn empty_state(ui: &mut egui::Ui, text: &str) {
    ui.centered_and_justified(|ui| ui.weak(text));
}
