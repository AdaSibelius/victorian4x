//! Load: every save in the folder, and why one of them cannot be loaded.

use super::{folder, heading, list, main_button, modal, problem};
use crate::files::{FileDesk, LoadDialog, Request};
use crate::saves::Content;

/// Returns the dialog unless it was closed.
pub fn show(
    ctx: &egui::Context,
    desk: &mut FileDesk,
    mut dialog: LoadDialog,
    in_campaign: bool,
) -> Option<LoadDialog> {
    let mut is_cancelled = false;
    let response = modal(ctx, "load").show(ctx, |ui| {
        heading(ui, "Load campaign");
        ui.scope(|ui| {
            let clicked = list::show(ui, desk, dialog.chosen.as_deref(), |_| true);
            if clicked.is_some() {
                dialog.chosen = clicked;
                dialog.problem = None;
            }
        });
        // The list changes while the dialog is open.
        let chosen = dialog.chosen.as_deref().and_then(|name| desk.find(name));
        let text = match (
            &dialog.problem,
            chosen.map(|save| (&save.name, &save.content)),
        ) {
            (Some(problem), _) => Some((problem.clone(), "")),
            (None, Some((name, Content::Unreadable(reason)))) => {
                let what = format!("“{name}” {}.", reason.in_a_sentence());
                Some((what, reason.explanation()))
            }
            _ => None,
        };
        if let Some((what, more)) = text {
            let goes_on = if in_campaign {
                "Your campaign goes on."
            } else {
                ""
            };
            explain(ui, &what, format!("{more} {goes_on}").trim());
        }
        ui.add_space(8.0);
        let name = chosen
            .filter(|save| !matches!(save.content, Content::Unreadable(_)))
            .map(|save| save.name.clone());
        ui.horizontal(|ui| {
            let clicked = main_button(ui, "Load", name.is_some()).clicked();
            if let (true, Some(name)) = (clicked, name) {
                dialog.problem = None;
                desk.request(Request::Load(name));
            }
            is_cancelled = ui.button("Cancel").clicked();
            if in_campaign {
                ui.weak("Loading first saves the campaign you are in as an autosave.");
            }
        });
        folder(ui, desk);
    });
    let is_closed = (is_cancelled || response.should_close()) && desk.opening.is_none();
    (!is_closed).then_some(dialog)
}

fn explain(ui: &mut egui::Ui, what: &str, more: &str) {
    let amber = ui.visuals().warn_fg_color;
    ui.add_space(8.0);
    egui::Frame::new()
        .stroke(egui::Stroke::new(1.0_f32, amber))
        .corner_radius(4)
        .inner_margin(10)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            problem(ui, amber, what, more);
        });
}
