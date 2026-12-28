//! Compact top bar: date and speed, national indicators, screen buttons, view toggles.

use defs::{Command, Snapshot, TickSpeed};
use egui::{Button, RichText};

use crate::shell::{MapLens, Screen, ShellState};

/// Indicators named by the design brief. Each shows a dash until the top bar goes live.
const INDICATORS: [&str; 8] = [
    "Treasury",
    "Bureaucracy",
    "Research",
    "Prices",
    "Living Std",
    "Freight",
    "Readiness",
    "Unrest",
];

pub fn show(
    ctx: &egui::Context,
    shell: &mut ShellState,
    snapshot: &Snapshot,
    commands: &mut Vec<Command>,
) {
    puffin::profile_function!();
    egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            date_and_speed(ui, snapshot, commands);
            if shell.sim_stopped {
                let text = "Simulation stopped. Restart Iron Ledger.";
                ui.colored_label(ui.visuals().error_fg_color, text);
            }
            ui.separator();
            indicators(ui);
        });
        ui.horizontal(|ui| {
            screen_buttons(ui, shell);
            ui.separator();
            view_toggles(ui, shell);
        });
        ui.add_space(4.0);
    });
}

fn date_and_speed(ui: &mut egui::Ui, snapshot: &Snapshot, commands: &mut Vec<Command>) {
    // Fixed width, so the controls do not shift as the date changes.
    let date = RichText::new(snapshot.date.to_string())
        .monospace()
        .strong();
    ui.add_sized([96.0, ui.spacing().interact_size.y], egui::Label::new(date));

    let paused = snapshot.speed == TickSpeed::Pause;
    let pause = Button::selectable(paused, "⏸");
    if ui
        .add(pause)
        .on_hover_text("Pause / resume (Space)")
        .clicked()
    {
        commands.push(Command::TogglePause);
    }
    for (index, speed) in TickSpeed::NUMBERED.into_iter().enumerate() {
        let key = index + 1;
        let button = Button::selectable(snapshot.speed == speed, key.to_string());
        if ui
            .add(button)
            .on_hover_text(format!("Speed {key} ({key})"))
            .clicked()
        {
            commands.push(Command::SetSpeed(speed));
        }
    }
    let running = snapshot.speed == TickSpeed::RunToInterrupt;
    let run = Button::selectable(running, "⏭");
    if ui
        .add(run)
        .on_hover_text("Run to next interrupt (⇧Space)")
        .clicked()
    {
        commands.push(Command::SetSpeed(TickSpeed::RunToInterrupt));
    }
    if ui
        .button("+1 day")
        .on_hover_text("Pause and advance one day")
        .clicked()
    {
        commands.push(Command::StepDay);
    }
}

fn indicators(ui: &mut egui::Ui) {
    for name in INDICATORS {
        ui.label(RichText::new(name).weak());
        ui.label("–").on_hover_text("Not in the top bar yet");
        ui.add_space(4.0);
    }
}

fn screen_buttons(ui: &mut egui::Ui, shell: &mut ShellState) {
    for screen in Screen::ALL {
        let text = format!("{} {}", screen.key().name(), screen.label());
        let open = shell.docked == Some(screen);
        if ui
            .selectable_label(open, text)
            .on_hover_text(screen.title())
            .clicked()
        {
            shell.toggle_screen(screen);
        }
        if screen == Screen::Cabinet {
            map_focus_button(ui, shell);
        }
    }
}

fn map_focus_button(ui: &mut egui::Ui, shell: &mut ShellState) {
    let text = format!("{} Map", egui::Key::F2.name());
    let hover = "Map Focus: close the docked pane";
    if ui
        .selectable_label(shell.docked.is_none(), text)
        .on_hover_text(hover)
        .clicked()
    {
        shell.docked = None;
    }
}

fn view_toggles(ui: &mut egui::Ui, shell: &mut ShellState) {
    egui::ComboBox::from_id_salt("map_lens")
        .selected_text(shell.lens.label())
        .show_ui(ui, |ui| {
            for lens in MapLens::ALL {
                ui.selectable_value(&mut shell.lens, lens, lens.label());
            }
        })
        .response
        .on_hover_text("Map Lens");
    ui.toggle_value(&mut shell.watch_list_open, "Watch List");
    ui.toggle_value(&mut shell.inspector_open, "Inspector")
        .on_hover_text("Esc closes");
}
