//! What floats over the map to choose its lens and to zoom.

use egui::{vec2, Id, Rect};

use super::geometry::{fit_camera, zoom_at};
use super::legend::{overlay_frame, CONTROLS};
use super::lenses::active_price_good;
use crate::shell::MapLens;
use crate::ui::view::View;

pub fn show(ctx: &egui::Context, rect: Rect, view: &mut View<'_>) {
    let origin = rect.min + vec2(10.0, 10.0);
    egui::Area::new(Id::new(CONTROLS))
        .fixed_pos(origin)
        .constrain_to(rect)
        .show(ctx, |ui| {
            overlay_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.weak("Lens");
                    lens_picker(ui, &mut view.shell.lens);
                    if view.shell.lens == MapLens::Price {
                        price_good_picker(ui, view);
                    }
                    ui.separator();
                    if ui.small_button("+").on_hover_text("Zoom in").clicked() {
                        zoom_at(&mut view.shell.map_camera, rect, rect.center(), 1.25);
                    }
                    if ui.small_button("−").on_hover_text("Zoom out").clicked() {
                        zoom_at(&mut view.shell.map_camera, rect, rect.center(), 0.8);
                    }
                    if ui
                        .small_button("Fit")
                        .on_hover_text("Fit scenario")
                        .clicked()
                    {
                        fit_camera(&mut view.shell.map_camera, view.facts, rect);
                    }
                });
            });
        });
}

fn lens_picker(ui: &mut egui::Ui, current: &mut MapLens) {
    egui::ComboBox::from_id_salt("map_lens")
        .width(150.0)
        .selected_text(current.label())
        .show_ui(ui, |ui| {
            for lens in MapLens::ALL {
                ui.selectable_value(current, lens, lens.label());
            }
        });
}

fn price_good_picker(ui: &mut egui::Ui, view: &mut View<'_>) {
    let goods = &view.facts.defs.goods;
    if goods.is_empty() {
        ui.weak("No goods");
        return;
    }
    let current = active_price_good(view.facts, view.shell.price_good);
    let label = current.map_or("Select good", |id| view.facts.good(id));
    egui::ComboBox::from_id_salt("map_price_good")
        .selected_text(label)
        .show_ui(ui, |ui| {
            for id in goods.ids() {
                if ui
                    .selectable_label(current == Some(id), view.facts.good(id))
                    .clicked()
                {
                    view.shell.price_good = Some(id);
                }
            }
        });
}
