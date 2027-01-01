//! What the player hears without having asked: that a campaign was saved, or could not be.

use std::time::Duration;

use defs::Command;
use egui::{Align2, Area, Color32, Frame, Id, Order, Rect, Sides, Stroke};

use crate::files::{Dialog, FileDesk, Notice, Request, SaveDialog};
use crate::ui::use_roomy_style;

const SHOWN: Duration = Duration::from_secs(4);
/// Below the controls of the map.
const BELOW_CONTROLS: f32 = 52.0;
const WIDTH: f32 = 748.0;

/// On the map, whose place is `map`.
pub fn show(ctx: &egui::Context, desk: &mut FileDesk, map: Rect, commands: &mut Vec<Command>) {
    let Some(notice) = desk.notice.take() else {
        return;
    };
    let is_kept = match &notice {
        Notice::Saved { name, since } => {
            let left = SHOWN.checked_sub(since.elapsed());
            if let Some(left) = left {
                ctx.request_repaint_after(left);
                let place = map.center_bottom() - egui::vec2(0.0, 10.0);
                panel(ctx, place, Align2::CENTER_BOTTOM, None, |ui| {
                    ui.label(format!("Saved as “{name}”."));
                });
            }
            left.is_some()
        }
        Notice::AutosaveFailed {
            reason,
            was_leaving,
        } => {
            let text = format!("Autosave failed: {reason}.");
            let more = if *was_leaving {
                "You are still in your campaign."
            } else {
                "The earlier autosaves are unharmed. Next try in 5 minutes."
            };
            problem(ctx, map, &text, more, |ui| {
                if ui.button("Save…").clicked() {
                    desk.open(Dialog::Save(SaveDialog::default()), commands);
                }
                if *was_leaving && ui.button("Leave without saving").clicked() {
                    desk.request(Request::LeaveUnsaved);
                }
            })
        }
        Notice::Other(text) => problem(ctx, map, text, "", |_| {}),
    };
    if is_kept {
        desk.notice = Some(notice);
    }
}

/// Returns whether the player has left it open.
fn problem(
    ctx: &egui::Context,
    map: Rect,
    text: &str,
    more: &str,
    buttons: impl FnOnce(&mut egui::Ui),
) -> bool {
    let red = ctx.style().visuals.error_fg_color;
    let place = map.center_top() + egui::vec2(0.0, BELOW_CONTROLS);
    let mut is_dismissed = false;
    panel(ctx, place, Align2::CENTER_TOP, Some(red), |ui| {
        ui.set_width(WIDTH.min(map.width() - 40.0));
        // From the right.
        let buttons = |ui: &mut egui::Ui| {
            is_dismissed = ui.button("Dismiss").clicked();
            buttons(ui);
        };
        let text = |ui: &mut egui::Ui| super::problem(ui, red, text, more);
        Sides::new()
            .shrink_left()
            .wrap_mode(egui::TextWrapMode::Wrap)
            .show(ui, text, buttons);
    });
    !is_dismissed
}

fn panel(
    ctx: &egui::Context,
    place: egui::Pos2,
    corner: Align2,
    edge: Option<Color32>,
    add: impl FnOnce(&mut egui::Ui),
) {
    let mut frame = Frame::window(&ctx.style()).inner_margin(10);
    if let Some(edge) = edge {
        frame = frame.stroke(Stroke::new(1.0_f32, edge));
    }
    Area::new(Id::new("notice"))
        .order(Order::Foreground)
        .pivot(corner)
        .fixed_pos(place)
        .show(ctx, |ui| {
            use_roomy_style(ui);
            frame.show(ui, add)
        });
}
