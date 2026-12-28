//! `⌘K` Command Palette modal UI and action dispatch.

mod catalog;

pub use catalog::{entries, PaletteAction};

use defs::Command;
use egui::{vec2, Align2, Color32, CornerRadius, Frame, Id, Key, RichText, Stroke};

use crate::ui::view::View;

pub fn input_id() -> Id {
    Id::new("palette_search_input")
}

pub fn show(ctx: &egui::Context, view: &mut View<'_>) {
    if !view.shell.palette_open {
        return;
    }
    puffin::profile_function!();

    let results = entries(view.facts, &view.shell.palette_query);
    if results.is_empty() {
        view.shell.palette_index = 0;
    } else if view.shell.palette_index >= results.len() {
        view.shell.palette_index = results.len() - 1;
    }

    let mut close = false;
    let mut activate: Option<PaletteAction> = None;

    ctx.input_mut(|input| {
        if input.consume_key(egui::Modifiers::NONE, Key::Escape) {
            close = true;
        } else if input.consume_key(egui::Modifiers::NONE, Key::ArrowDown) && !results.is_empty() {
            view.shell.palette_index = (view.shell.palette_index + 1) % results.len();
        } else if input.consume_key(egui::Modifiers::NONE, Key::ArrowUp) && !results.is_empty() {
            view.shell.palette_index =
                (view.shell.palette_index + results.len() - 1) % results.len();
        } else if input.consume_key(egui::Modifiers::NONE, Key::Enter) {
            if let Some(item) = results.get(view.shell.palette_index) {
                activate = Some(item.action.clone());
                close = true;
            }
        }
    });

    let input_id = input_id();
    if let Some(action) = activate.take() {
        execute(view, action);
    }
    if close {
        ctx.memory_mut(|memory| memory.surrender_focus(input_id));
        view.shell.close_palette();
        return;
    }

    let screen = ctx.content_rect();
    egui::Area::new(Id::new("palette_backdrop"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, response) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
            ui.painter()
                .rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(6, 9, 14, 150));
            if response.clicked() {
                close = true;
            }
        });

    let width = (screen.width() * 0.44).clamp(400.0, 560.0);
    egui::Area::new(Id::new("command_palette"))
        .order(egui::Order::Foreground)
        .anchor(Align2::CENTER_TOP, vec2(0.0, 76.0))
        .show(ctx, |ui| {
            let frame = Frame::new()
                .fill(Color32::from_rgb(22, 27, 36))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(72, 86, 108)))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(egui::Margin::same(10));
            frame.show(ui, |ui| {
                ui.set_width(width);
                let edit = egui::TextEdit::singleline(&mut view.shell.palette_query)
                    .id(input_id)
                    .hint_text("Jump to screen, lens, node, good, building, link…")
                    .desired_width(f32::INFINITY);
                let response = ui.add(edit);
                if !response.has_focus() {
                    response.request_focus();
                }
                if response.changed() {
                    view.shell.palette_index = 0;
                }
                ui.add_space(4.0);
                ui.separator();

                if results.is_empty() {
                    ui.add_space(8.0);
                    ui.weak("No matching screens, lenses, or entities.");
                } else {
                    egui::ScrollArea::vertical()
                        .max_height(320.0)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            for (index, item) in results.iter().enumerate() {
                                let selected = index == view.shell.palette_index;
                                let row_text = format!("[{}] {}", item.category, item.label);
                                let row = ui.horizontal(|ui| {
                                    let btn = egui::Button::selectable(selected, row_text);
                                    let clicked = ui.add(btn).clicked();
                                    if !item.hint.is_empty() {
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| ui.label(RichText::new(&item.hint).weak().small()),
                                        );
                                    }
                                    clicked
                                });
                                if row.inner {
                                    activate = Some(item.action.clone());
                                    close = true;
                                }
                            }
                        });
                }
                ui.add_space(4.0);
                ui.weak("↑/↓ select · Enter open · Esc close");
            });
        });

    if let Some(action) = activate {
        execute(view, action);
    }
    if close {
        ctx.memory_mut(|memory| memory.surrender_focus(input_id));
        view.shell.close_palette();
    }
}

pub fn execute(view: &mut View<'_>, action: PaletteAction) {
    match action {
        PaletteAction::OpenScreen(screen) => view.shell.docked = Some(screen),
        PaletteAction::MapFocus => view.shell.docked = None,
        PaletteAction::SetLens(lens) => view.shell.lens = lens,
        PaletteAction::Select(selection) => view.shell.select(selection),
        PaletteAction::TogglePause => view.commands.push(Command::TogglePause),
        PaletteAction::FitMap => view.shell.map_camera.fitted = false,
        PaletteAction::ToggleMute => view.shell.audio_muted = !view.shell.audio_muted,
        PaletteAction::ToggleWatchList => view.shell.watch_list_open = !view.shell.watch_list_open,
        PaletteAction::ToggleEventLog => view.shell.event_log_open = !view.shell.event_log_open,
    }
}
