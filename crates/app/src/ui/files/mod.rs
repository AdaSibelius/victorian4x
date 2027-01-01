//! Saving and loading: the Game menu, the two dialogs, and notices.

mod list;
mod load_dialog;
mod notices;
mod save_dialog;
pub mod when;

use egui::text::{LayoutJob, TextFormat};
use egui::{Button, Color32, Frame, Id, Margin, Modal, RichText, TextStyle};

use defs::{Command, TickSpeed};

use crate::facts::Facts;
use crate::files::{Dialog, FileDesk, LoadDialog, Request, SaveDialog};
use crate::ui::use_roomy_style;
use crate::ui::view::View;

pub use notices::show as notices;

const WIDTH: f32 = 900.0;
const MARGIN: i8 = 20;

pub fn menu(ui: &mut egui::Ui, view: &mut View<'_>) {
    let desk = &mut view.shell.files;
    let hover = "Save, load, and the start screen";
    let menu = ui.menu_button("Game", |ui| {
        ui.set_min_width(230.0);
        if ui.add(Button::new("Save…").shortcut_text("⌘S")).clicked() {
            desk.open(Dialog::Save(SaveDialog::default()), view.commands);
        }
        if ui.add(Button::new("Load…").shortcut_text("⌘O")).clicked() {
            desk.open(Dialog::Load(LoadDialog::default()), view.commands);
        }
        ui.separator();
        if ui.button("Back to the start screen").clicked() {
            // No day may pass between the autosave and the end of the campaign.
            view.commands.push(Command::SetSpeed(TickSpeed::Pause));
            desk.request(Request::ToStartScreen);
        }
        if ui.button("Show saves in Finder").clicked() {
            desk.request(Request::ShowFolder);
        }
        ui.separator();
        ui.weak(match desk.last_autosave {
            Some(at) => format!("Last autosave {}", when::ago(at.elapsed())),
            None => "No autosave yet".to_owned(),
        });
    });
    menu.response.on_hover_text(hover);
}

/// The open dialog, and what the window waits for. `facts` are those of the running campaign.
pub fn dialogs(ctx: &egui::Context, desk: &mut FileDesk, facts: Option<Facts<'_>>) {
    match desk.dialog.take() {
        Some(Dialog::Save(dialog)) => {
            let kept = facts.and_then(|facts| save_dialog::show(ctx, desk, dialog, facts));
            desk.dialog = kept.map(Dialog::Save);
        }
        Some(Dialog::Load(dialog)) => {
            let kept = load_dialog::show(ctx, desk, dialog, facts.is_some());
            desk.dialog = kept.map(Dialog::Load);
        }
        None => {}
    }
    if let Some(opening) = &desk.opening {
        modal(ctx, "opening").show(ctx, |ui| {
            use_roomy_style(ui);
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(opening);
            })
        });
    }
}

fn modal(ctx: &egui::Context, name: &str) -> Modal {
    let frame = Frame::window(&ctx.style()).inner_margin(Margin::same(MARGIN));
    Modal::new(Id::new(name))
        .frame(frame)
        .backdrop_color(Color32::from_rgba_unmultiplied(13, 17, 23, 166))
}

/// The first thing in a dialog.
fn heading(ui: &mut egui::Ui, text: &str) {
    ui.set_width(WIDTH);
    use_roomy_style(ui);
    ui.label(RichText::new(text).size(18.0).strong());
    ui.add_space(6.0);
}

/// The one thing to do here, if it can be done.
fn main_button(ui: &mut egui::Ui, text: &str, is_enabled: bool) -> egui::Response {
    let fill = ui.visuals().selection.bg_fill;
    let white = RichText::new(text).color(Color32::WHITE);
    ui.scope(|ui| {
        ui.spacing_mut().button_padding = egui::vec2(18.0, 4.0);
        ui.add_enabled(is_enabled, Button::new(white).fill(fill))
    })
    .inner
}

/// A problem in color, and then what it means for the player, in one text that wraps as a whole.
fn problem(ui: &mut egui::Ui, color: Color32, what: &str, more: &str) {
    let font = TextStyle::Body.resolve(ui.style());
    let mut text = LayoutJob::default();
    text.append(what, 0.0, TextFormat::simple(font.clone(), color));
    if !more.is_empty() {
        let plain = TextFormat::simple(font, ui.visuals().text_color());
        text.append(&format!(" {more}"), 0.0, plain);
    }
    ui.label(text);
}

fn folder(ui: &mut egui::Ui, desk: &mut FileDesk) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.weak(format!("Folder: {}", desk.folder.display()));
        if ui.button("Show in Finder").clicked() {
            desk.request(Request::ShowFolder);
        }
    });
}
