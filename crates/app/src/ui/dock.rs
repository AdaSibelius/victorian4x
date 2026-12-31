//! Docked split-pane that holds one management screen beside or below the map.

use super::ledgers;
use super::view::View;
use crate::shell::{DockSide, Scope, Screen};

/// The pane may take at most this share of the space, so the map always stays visible.
const MAX_SHARE: f32 = 0.6;

pub fn show(ctx: &egui::Context, view: &mut View<'_>) {
    puffin::profile_function!();
    let Some(screen) = view.shell.docked else {
        return;
    };
    let available = ctx.available_rect().size() * MAX_SHARE;
    match view.shell.dock_side {
        DockSide::Beside => {
            egui::SidePanel::right("dock_beside")
                .default_width(900.0)
                .width_range(available.x.min(320.0)..=available.x)
                .show(ctx, |ui| contents(ui, view, screen));
        }
        DockSide::Below => {
            egui::TopBottomPanel::bottom("dock_below")
                .resizable(true)
                .default_height(320.0)
                .height_range(available.y.min(160.0)..=available.y)
                .show(ctx, |ui| contents(ui, view, screen));
        }
    }
}

fn contents(ui: &mut egui::Ui, view: &mut View<'_>, screen: Screen) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.heading(screen.title());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .button("Close")
                .on_hover_text("Only the map (M)")
                .clicked()
            {
                view.shell.docked = None;
            }
            ui.selectable_value(&mut view.shell.dock_side, DockSide::Below, "Below");
            ui.selectable_value(&mut view.shell.dock_side, DockSide::Beside, "Beside");
            if screen.has_scope() {
                ui.separator();
                let scope = &mut view.shell.scope;
                ui.selectable_value(scope, Scope::World, "World");
                ui.selectable_value(scope, Scope::Ours, "Own country");
            }
            orders_note(ui, view);
        });
    });
    ui.separator();
    ledgers::show(ui, view, screen);
}

/// What became of the player's orders. In the title row, because a line of its own would move the
/// button the player is about to click again.
fn orders_note(ui: &mut egui::Ui, view: &View<'_>) {
    let snapshot = view.facts.snapshot;
    let waiting = snapshot.waiting.len();
    let text = if let Some(refusal) = &snapshot.refusal {
        let text = format!("Refused: {refusal}");
        egui::RichText::new(text).color(ui.visuals().warn_fg_color)
    } else if waiting > 0 {
        egui::RichText::new(format!("Orders for the next day: {waiting}")).weak()
    } else {
        return;
    };
    ui.add_space(8.0);
    ui.add(egui::Label::new(text).truncate());
}
