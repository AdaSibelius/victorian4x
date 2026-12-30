//! The collapsible drawer on the right that explains whatever is selected.

mod company_links;
mod derivation;
mod details;
mod diplomatic_links;
pub mod links;
pub mod sparkline;

use super::view::View;
use crate::selection::Selection;

pub fn show(ctx: &egui::Context, view: &mut View<'_>) {
    puffin::profile_function!();
    egui::SidePanel::right("inspector")
        .default_width(330.0)
        .width_range(260.0..=480.0)
        .show_animated(ctx, view.shell.inspector_open, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.heading("Inspector");
                let back = ui
                    .add_enabled(view.shell.history.can_back(), egui::Button::new("◀"))
                    .on_hover_text("Back (⌘[)");
                if back.clicked() {
                    view.shell.navigate_back();
                }
                let forward = ui
                    .add_enabled(view.shell.history.can_forward(), egui::Button::new("▶"))
                    .on_hover_text("Forward (⌘])");
                if forward.clicked() {
                    view.shell.navigate_forward();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Close").on_hover_text("Esc").clicked() {
                        view.shell.inspector_open = false;
                    }
                    if let Some(selection) = view.shell.selection {
                        pin(ui, view, selection);
                    }
                });
            });
            ui.separator();
            match view.shell.selection {
                Some(selection) => {
                    let area = egui::ScrollArea::vertical().auto_shrink(false);
                    // A new subject starts at its top.
                    let area = area.id_salt(format!("{:?}", selection.subject));
                    area.show(ui, |ui| contents(ui, view, selection));
                }
                None => super::empty_state(ui, "Click a row, a name, or a number."),
            }
        });
}

fn pin(ui: &mut egui::Ui, view: &mut View<'_>, selection: Selection) {
    let pinned = view.shell.pins.contains(&selection);
    let text = if pinned { "Unpin" } else { "Pin" };
    let hover = "Keep it on the Watch List";
    if ui.button(text).on_hover_text(hover).clicked() {
        view.shell.toggle_pin(selection);
    }
}

fn contents(ui: &mut egui::Ui, view: &mut View<'_>, selection: Selection) {
    let subject = selection.subject;
    ui.strong(view.facts.subject(subject));
    if let Some(measure) = selection.measure {
        derivation::show(ui, view, measure);
        sparkline::show(ui, view.facts, measure);
        ui.separator();
    } else if let crate::selection::Subject::DraftStat(parts, stat) = subject {
        derivation::show_draft(ui, view, parts, stat);
        ui.separator();
    } else if let crate::selection::Subject::DraftDemands(draft) = subject {
        derivation::show_demands(ui, view, draft);
        ui.separator();
    }
    details::show(ui, view, subject);
    links::show(ui, view, subject);
}
