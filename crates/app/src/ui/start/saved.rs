//! What was saved: the newest campaign to go on with, and the latest saves of the player.

use egui::{Label, Layout, RichText, Sense, Ui};

use super::{main_button, use_large_buttons};
use crate::files::{FileDesk, Request};
use crate::saves::{is_autosave, Content, SaveEntry, Unreadable};
use crate::ui::files::when;

const RECENT: usize = 3;

/// Returns whether the player wants to see all saves.
pub fn show(ui: &mut Ui, desk: &mut FileDesk) -> bool {
    ui.add_space(14.0);
    ui.label(RichText::new("Iron Ledger").size(30.0).strong());
    ui.weak("1836 to 1914");
    ui.add_space(22.0);
    title(ui, "Continue");
    if let Some(reason) = &desk.list_problem {
        let text = format!("The saves cannot be listed: {reason}.");
        ui.colored_label(ui.visuals().error_fg_color, text);
        return false;
    }
    if desk.saves.is_empty() {
        ui.weak("No saved campaign yet. The game saves every five minutes, and when you quit.");
        return false;
    }
    let newest = desk.newest().map(|(save, _)| save.name.clone());
    go_on(ui, desk);
    let recent = desk.saves.iter().filter(|save| !is_autosave(&save.name));
    let recent = recent.filter(|save| Some(&save.name) != newest.as_ref());
    let recent: Vec<_> = recent.take(RECENT).cloned().collect();
    if !recent.is_empty() {
        ui.add_space(18.0);
        title(ui, "Recent saves");
        for save in &recent {
            if link(ui, save) {
                desk.request(Request::Load(save.name.clone()));
            }
        }
    }
    ui.add_space(8.0);
    ui.button("All saves… ⌘O").clicked()
}

fn title(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(18.0).strong());
    ui.add_space(4.0);
}

fn go_on(ui: &mut Ui, desk: &mut FileDesk) {
    let damaged = desk.saves.first().filter(|save| is_unreadable(save));
    let warning =
        damaged.map(|save| format!("The newest save, “{}”, cannot be loaded.", save.name));
    let mut load = None;
    let frame = egui::Frame::window(ui.style()).shadow(egui::Shadow::NONE);
    frame.inner_margin(14).show(ui, |ui| {
        ui.set_width(ui.available_width());
        if let Some(warning) = &warning {
            ui.colored_label(ui.visuals().warn_fg_color, warning);
        }
        match desk.newest() {
            Some((save, campaign)) => {
                let text = format!("{}, {}", campaign.country, campaign.date);
                ui.label(RichText::new(text).size(16.0).strong());
                let written = when::written(save.written);
                ui.weak(if is_autosave(&save.name) {
                    format!("{}, autosave of {written}", campaign.map.name())
                } else {
                    format!("{}, “{}” of {written}", campaign.map.name(), save.name)
                });
                ui.add_space(6.0);
                use_large_buttons(ui);
                if ui.add(main_button(ui, "Continue")).clicked() {
                    load = Some(save.name.clone());
                }
            }
            None if desk.saves.iter().all(is_unreadable) => {
                ui.weak("None of the saves can be loaded.");
            }
            None => {
                ui.weak("Reading the saves…");
            }
        }
    });
    if let Some(name) = load {
        desk.request(Request::Load(name));
    }
}

fn is_unreadable(save: &SaveEntry) -> bool {
    matches!(save.content, Content::Unreadable(_))
}

/// Returns whether the player wants to load it.
fn link(ui: &mut Ui, save: &SaveEntry) -> bool {
    let row = ui.horizontal(|ui| {
        let end = Layout::right_to_left(egui::Align::Center);
        ui.with_layout(end, |ui| {
            ui.weak(when::written(save.written));
            ui.with_layout(Layout::left_to_right(egui::Align::Center), |ui| {
                let visuals = ui.visuals();
                let (name, sense) = match &save.content {
                    Content::Unreadable(reason) => {
                        let why = match reason {
                            Unreadable::Damaged => "damaged",
                            Unreadable::Newer { .. } => "too new",
                            Unreadable::NoSave => "no save",
                            Unreadable::Disk(_) => "unreadable",
                        };
                        let name = RichText::new(format!("{}, {why}", save.name));
                        (name.color(visuals.warn_fg_color), Sense::hover())
                    }
                    _ => {
                        let name = RichText::new(&save.name).underline();
                        (name.color(visuals.hyperlink_color), Sense::click())
                    }
                };
                let label = Label::new(name).truncate().selectable(false).sense(sense);
                let response = ui.add(label);
                match &save.content {
                    Content::Unreadable(reason) => {
                        response.on_hover_text(reason.to_string());
                        false
                    }
                    _ => {
                        let pointer = egui::CursorIcon::PointingHand;
                        response.on_hover_cursor(pointer).clicked()
                    }
                }
            })
            .inner
        })
        .inner
    });
    row.inner
}
