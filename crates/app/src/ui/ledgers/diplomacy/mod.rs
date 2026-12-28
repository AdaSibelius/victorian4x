//! F10: rival powers, everything between the player and the one picked, wars, and colonies.

mod colonies_panel;
mod demands_panel;
mod powers_table;
mod treaties_panel;
mod wars_panel;

use defs::{Command, CountryId, WorldCommand};
use egui::{Align, Layout, UiBuilder};

use crate::selection::Subject;
use crate::ui::view::View;

pub fn show(ui: &mut egui::Ui, view: &mut View<'_>) {
    let rivals: Vec<_> = view.facts.rivals().collect();
    let Some((player, power)) = view.facts.player().zip(picked(view, &rivals)) else {
        crate::ui::empty_state(ui, "There are no other powers.");
        return;
    };
    powers_table::show(ui, view, rivals);
    super::lower_half(ui, "diplomacy_wars", |ui| {
        halves(
            ui,
            view,
            |ui, view| wars_panel::show(ui, view, player),
            |ui, view| colonies_panel::show(ui, view, player),
        );
    });
    halves(
        ui,
        view,
        |ui, view| treaties_panel::show(ui, view, player, power),
        |ui, view| demands_panel::show(ui, view, player, power),
    );
}

/// The power that was selected last, on this screen or any other. At first, the first one.
fn picked(view: &mut View<'_>, rivals: &[CountryId]) -> Option<CountryId> {
    let negotiation = &mut view.shell.negotiation;
    if let Some(Subject::Country(id)) = view.shell.selection.map(|selected| selected.subject) {
        if rivals.contains(&id) {
            negotiation.pick(id);
        }
    }
    if negotiation.power().is_none() {
        negotiation.pick(*rivals.first()?);
    }
    negotiation.power()
}

type Panel<'a> = &'a mut dyn FnMut(&mut egui::Ui, &mut View<'_>);

/// Two panels side by side that scroll on their own.
fn halves(
    ui: &mut egui::Ui,
    view: &mut View<'_>,
    mut left: impl FnMut(&mut egui::Ui, &mut View<'_>),
    mut right: impl FnMut(&mut egui::Ui, &mut View<'_>),
) {
    // Columns reach down to the edge of their `Ui`. Without one of their own that would be the
    // edge of the lower half, where they would take its clicks.
    let space = UiBuilder::new().max_rect(ui.available_rect_before_wrap());
    let panels: [(&str, Panel<'_>); 2] = [("left", &mut left), ("right", &mut right)];
    ui.scope_builder(space, |ui| {
        ui.columns(2, |columns| {
            for (ui, (id, panel)) in columns.iter_mut().zip(panels) {
                let area = egui::ScrollArea::vertical().id_salt(id).auto_shrink(false);
                area.show(ui, |ui| {
                    // Numbers at the end of one panel stand clear of names in the next.
                    let margin = egui::Margin {
                        right: 12,
                        ..Default::default()
                    };
                    egui::Frame::new()
                        .inner_margin(margin)
                        .show(ui, |ui| panel(ui, view));
                });
            }
        });
    });
}

/// A line of a panel. `add` fills it from the right; what it adds last takes the space that is
/// left.
fn line(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    let size = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
    ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), add);
}

/// The start of a [`line`], added last.
fn start(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    ui.with_layout(Layout::left_to_right(Align::Center), add);
}

/// A button that gives an order, or a note that it was given and waits for the next day.
fn order(ui: &mut egui::Ui, view: &mut View<'_>, text: &str, hover: &str, command: WorldCommand) {
    let waiting = view.facts.snapshot.waiting.contains(&command);
    if waiting || view.commands.contains(&Command::World(command)) {
        ui.weak("Ordered").on_hover_text(hover);
    } else if ui.button(text).on_hover_text(hover).clicked() {
        view.order(command);
    }
}
