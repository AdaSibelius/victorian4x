//! Save: a name, and a question before an earlier save is replaced.

use egui::{Key, TextEdit};

use super::{folder, heading, list, main_button, modal, when};
use crate::facts::Facts;
use crate::files::{FileDesk, Request, SaveDialog, SaveState};
use crate::saves::{check_name, is_autosave, suggested_name, Content};
use crate::ui::field;

/// Returns the dialog unless it was closed.
pub fn show(
    ctx: &egui::Context,
    desk: &mut FileDesk,
    mut dialog: SaveDialog,
    facts: Facts<'_>,
) -> Option<SaveDialog> {
    let is_saving = dialog.state == SaveState::Saving;
    let mut is_cancelled = false;
    let response = modal(ctx, "save").show(ctx, |ui| {
        heading(ui, "Save campaign");
        ui.add_enabled_ui(!is_saving, |ui| {
            is_cancelled = name_row(ui, desk, &mut dialog, facts);
            state(ui, desk, &dialog);
            ui.add_space(6.0);
            ui.weak(
                "Your saves. Click one to save over it; the game asks before it replaces a file.",
            );
            let chosen = dialog.name.as_deref().map(str::trim);
            let clicked = list::show(ui, desk, chosen, |save| !is_autosave(&save.name));
            if clicked.is_some() {
                dialog.name = clicked;
                dialog.state = SaveState::Asking;
            }
            folder(ui, desk);
        });
    });
    let is_closed = (is_cancelled || response.should_close()) && !is_saving;
    (!is_closed).then_some(dialog)
}

/// Returns whether the player has cancelled.
fn name_row(
    ui: &mut egui::Ui,
    desk: &mut FileDesk,
    dialog: &mut SaveDialog,
    facts: Facts<'_>,
) -> bool {
    let is_new = dialog.name.is_none();
    let name = dialog.name.get_or_insert_with(|| {
        let country = facts.player().map_or("Nobody", |id| facts.country(id));
        suggested_name(country, facts.snapshot.date)
    });
    let row = ui.horizontal(|ui| {
        let label = ui.weak("Name");
        let buttons = 184.0;
        let edit = TextEdit::singleline(name).desired_width(ui.available_width() - buttons);
        let edit = field(ui, edit).labelled_by(label.id);
        if is_new {
            edit.request_focus();
        }
        if edit.changed() {
            dialog.state = SaveState::Asking;
        }
        let checked = check_name(name);
        let replace = matches!(&dialog.state, SaveState::Confirming(taken) if checked == Ok(taken));
        let text = match &dialog.state {
            SaveState::Confirming(_) => "Replace",
            SaveState::Failed(_) => "Try again",
            SaveState::Saving => "Saving…",
            SaveState::Asking => "Save",
        };
        let is_entered = edit.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
        let is_clicked = main_button(ui, text, checked.is_ok()).clicked();
        if let (true, Ok(name)) = (is_clicked || is_entered, checked) {
            let name = name.to_owned();
            desk.request(Request::Save { name, replace });
            dialog.state = SaveState::Saving;
        }
        ui.button("Cancel").clicked()
    });
    row.inner
}

/// What the dialog has to say about the name or the last try.
fn state(ui: &mut egui::Ui, desk: &FileDesk, dialog: &SaveDialog) {
    let (amber, red) = (ui.visuals().warn_fg_color, ui.visuals().error_fg_color);
    match &dialog.state {
        SaveState::Confirming(name) => {
            let about = match desk.find(name) {
                Some(save) => {
                    let written = when::written(save.written);
                    match &save.content {
                        Content::Campaign(it) => {
                            format!(": {} on {}, saved {written}", it.country, it.date)
                        }
                        _ => format!(", saved {written}"),
                    }
                }
                None => String::new(),
            };
            let text = format!("“{name}” exists{about}. Replace it?");
            ui.colored_label(amber, text);
        }
        SaveState::Failed(problem) => {
            ui.colored_label(red, problem);
        }
        SaveState::Asking | SaveState::Saving => {
            let name = dialog.name.as_deref().unwrap_or_default();
            if let Err(problem) = check_name(name) {
                ui.colored_label(amber, problem);
            }
        }
    }
}
