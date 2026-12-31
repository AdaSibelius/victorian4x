//! The top bar in two rows: date, speed, and national indicators above the buttons.

mod buttons;

use defs::{Command, Measure, Snapshot, TickSpeed};
use egui::{Button, RichText};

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
        ui.horizontal(|ui| buttons::show(ui, view));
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
    live_indicator(
        ui,
        view,
        "Treasury",
        player.map(Measure::Treasury),
        "Cash, and what the last week added to it (F8)",
    );
    if let Some(country) = player {
        view.short_number(ui, Measure::WeekNet(country));
    }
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
        "Living std",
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
        Some(measure) => view.short_number(ui, measure),
        None => {
            ui.weak("–");
        }
    }
}
