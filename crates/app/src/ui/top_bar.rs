//! Compact top bar: date and speed, national indicators, screen buttons, view toggles.

use defs::{Command, Measure, Snapshot, TickSpeed};
use egui::{Button, RichText};

use crate::alerts;
use crate::shell::{MapLens, Screen, ShellState};
use crate::ui::view::View;

pub fn show(ctx: &egui::Context, view: &mut View<'_>) {
    puffin::profile_function!();
    egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            date_and_speed(ui, view.facts.snapshot, view.commands);
            if view.shell.sim_stopped {
                let text = "Simulation stopped. Restart Iron Ledger.";
                ui.colored_label(ui.visuals().error_fg_color, text);
            }
            ui.separator();
            indicators(ui, view);
        });
        ui.horizontal_wrapped(|ui| {
            screen_buttons(ui, view.shell);
            ui.separator();
            view_toggles(ui, view.shell);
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

fn indicators(ui: &mut egui::Ui, view: &mut View<'_>) {
    let player = view.facts.player();
    // Live Treasury (cash & weekly net)
    ui.label(RichText::new("Treasury").weak());
    if let Some(country) = player {
        view.number(ui, Measure::Treasury(country));
        view.number(ui, Measure::WeekNet(country));
    } else {
        ui.weak("–");
    }
    ui.add_space(4.0);

    live_indicator(
        ui,
        view,
        "Bureaucracy",
        player.map(Measure::Bureaucracy),
        "Spare bureaucracy after governing population and colonies (F7)",
    );
    live_indicator(
        ui,
        view,
        "Research",
        player.map(Measure::ResearchPoints),
        "Research points earned per week across all branches (F11)",
    );

    live_indicator(
        ui,
        view,
        "Prices",
        player.map(Measure::PriceIndex),
        "Mean price vs base across domestic markets",
    );
    live_indicator(
        ui,
        view,
        "Living Std",
        player.map(Measure::AverageStandardOfLiving),
        "National population-weighted standard of living (0–20)",
    );
    live_indicator(
        ui,
        view,
        "Freight",
        player.map(Measure::NationalFreightLoad),
        "Capacity-weighted load across domestic and border links",
    );

    live_indicator(
        ui,
        view,
        "Readiness",
        player.map(Measure::NationalReadiness),
        "Average readiness across active fleets and armies (F9)",
    );
    live_indicator(
        ui,
        view,
        "Unrest",
        player.map(Measure::Unrest),
        "Share of national clout turned against the government (F7)",
    );

    alert_badges(ui, view);
}

fn live_indicator(
    ui: &mut egui::Ui,
    view: &mut View<'_>,
    label: &str,
    measure: Option<Measure>,
    hover: &str,
) {
    ui.label(RichText::new(label).weak()).on_hover_text(hover);
    match measure {
        Some(measure) => view.number(ui, measure),
        None => {
            ui.weak("–");
        }
    }
    ui.add_space(4.0);
}

/// How many kinds of problems there are, and next to them those that other countries are behind.
fn alert_badges(ui: &mut egui::Ui, view: &mut View<'_>) {
    let problems = alerts::problems(view.facts);
    let diplomatic = problems.iter().filter(|p| p.is_diplomatic()).count();
    let badges = [
        ("Alerts", problems.len(), Screen::Cabinet),
        ("Diplomatic", diplomatic, Screen::Diplomacy),
    ];
    for (name, count, screen) in badges {
        let text = RichText::new(format!("{name}: {count}"));
        let text = if count > 0 {
            text.color(ui.visuals().warn_fg_color).strong()
        } else {
            text.weak()
        };
        let hover = format!("Open {} ({})", screen.title(), screen.key().name());
        let badge = ui.add(Button::new(text).frame(count > 0));
        if badge.on_hover_text(hover).clicked() {
            view.shell.docked = Some(screen);
        }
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
    let text = format!("{} Map", egui::Key::M.name());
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
        .width(150.0)
        .selected_text(shell.lens.label())
        .show_ui(ui, |ui| {
            for lens in MapLens::ALL {
                ui.selectable_value(&mut shell.lens, lens, lens.label());
            }
        })
        .response
        .on_hover_text("Map Lens");
    if ui
        .button("⌘K")
        .on_hover_text("Command Palette (⌘K)")
        .clicked()
    {
        shell.open_palette();
    }
    ui.toggle_value(&mut shell.watch_list_open, "Watch List");
    ui.toggle_value(&mut shell.inspector_open, "Inspector")
        .on_hover_text("Esc closes");
    let mute_label = if shell.audio_muted {
        "🔇 Muted"
    } else {
        "🔊 Audio"
    };
    ui.toggle_value(&mut shell.audio_muted, mute_label)
        .on_hover_text("Mute or unmute unobtrusive audio cues (D7)");
}
