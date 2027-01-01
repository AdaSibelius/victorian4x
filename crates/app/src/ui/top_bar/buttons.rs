//! The second row of the top bar: what opens the screens, and what shows and hides the panels.

use egui::{Align, Align2, Atom, Button, Color32, FontId, Id, Layout, TextStyle};

use crate::alerts::{self, Problem};
use crate::facts::numbers::amount;
use crate::shell::{Screen, ShellState};
use crate::ui::files;
use crate::ui::view::View;

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    let problems = alerts::problems(view.facts);
    for screen in Screen::ALL {
        screen_button(ui, view.shell, screen, alerts_on(screen, &problems));
        if screen == Screen::Cabinet {
            map_focus_button(ui, view.shell);
        }
    }
    let rest = Layout::right_to_left(Align::Center);
    ui.with_layout(rest, |ui| {
        view_toggles(ui, view.shell);
        files::menu(ui, view);
    });
}

/// How many kinds of problems a screen lists: the Cabinet all of them, and Diplomacy those that
/// other countries are behind.
fn alerts_on(screen: Screen, problems: &[Problem]) -> usize {
    match screen {
        Screen::Cabinet => problems.len(),
        Screen::Diplomacy => problems.iter().filter(|it| it.is_diplomatic()).count(),
        _ => 0,
    }
}

fn screen_button(ui: &mut egui::Ui, shell: &mut ShellState, screen: Screen, alerts: usize) {
    let name = format!("{} {}", screen.key().name(), screen.label());
    let is_open = shell.docked == Some(screen);
    let (response, hover) = if alerts == 0 {
        let button = Button::selectable(is_open, name);
        (ui.add(button), screen.title().to_owned())
    } else {
        let hover = format!(
            "{}: {}",
            screen.title(),
            amount(alerts, ["alert", "alerts"])
        );
        (badged(ui, is_open, name, alerts), hover)
    };
    if response.on_hover_text(hover).clicked() {
        shell.toggle_screen(screen);
    }
}

/// A button with a number in an amber pill behind its name.
fn badged(ui: &mut egui::Ui, is_open: bool, name: String, count: usize) -> egui::Response {
    let font = FontId::proportional(TextStyle::Small.resolve(ui.style()).size + 1.0);
    let ink = Color32::from_rgb(20, 25, 34);
    let count = ui.painter().layout_no_wrap(count.to_string(), font, ink);
    let pill = Id::new("alerts");
    let size = egui::vec2((count.size().x + 7.0).max(14.0), 14.0);
    let button = Button::selectable(is_open, (name, Atom::custom(pill, size)));
    let button = button.atom_ui(ui);
    if let Some(area) = button.rect(pill) {
        let amber = ui.visuals().warn_fg_color;
        ui.painter().rect_filled(area, 7.0, amber);
        let corner = Align2::CENTER_CENTER
            .align_size_within_rect(count.size(), area)
            .min;
        ui.painter().galley(corner, count, ink);
    }
    button.response
}

fn map_focus_button(ui: &mut egui::Ui, shell: &mut ShellState) {
    let text = format!("{} Map", egui::Key::M.name());
    let hover = "Only the map: close the open screen";
    if ui
        .selectable_label(shell.docked.is_none(), text)
        .on_hover_text(hover)
        .clicked()
    {
        shell.docked = None;
    }
}

/// From right to left.
fn view_toggles(ui: &mut egui::Ui, shell: &mut ShellState) {
    let (icon, hover) = if shell.audio_muted {
        ("🔇", "Sound is off")
    } else {
        ("🔊", "Sound is on")
    };
    ui.toggle_value(&mut shell.audio_muted, icon)
        .on_hover_text(hover);
    ui.toggle_value(&mut shell.inspector_open, "Inspector")
        .on_hover_text("Esc closes");
    ui.toggle_value(&mut shell.watch_list_open, "Watch list");
    if ui
        .button("⌘K")
        .on_hover_text("Command palette (⌘K)")
        .clicked()
    {
        shell.open_palette();
    }
}
