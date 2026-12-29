//! Map lens legends, status summaries, and floating map controls overlay.

use defs::{GoodId, Measure};
use egui::{vec2, Align2, Color32, CornerRadius, Frame, Id, Rect, RichText, Sense};

use super::colors::{
    country_color, load_color, price_color, shortage_color, sol_color, CONGESTION_THRESHOLD,
    SHORTAGE_THRESHOLD,
};
use super::geometry::{fit_camera, zoom_at};
use super::lenses::{active_price_good, worst_shortage};
use super::military;
use crate::facts::Facts;
use crate::shell::MapLens;
use crate::ui::view::View;

#[derive(Clone, Debug)]
pub struct LegendEntry {
    pub color: Color32,
    pub label: String,
}

#[derive(Clone, Debug)]
pub struct LensReport {
    pub title: String,
    pub status: Option<String>,
    pub legend: Vec<LegendEntry>,
}

/// Legend and honest empty/summary status for the active lens.
pub fn lens_report(facts: Facts<'_>, lens: MapLens, price_good: Option<GoodId>) -> LensReport {
    match lens {
        MapLens::Political => {
            let mut legend: Vec<LegendEntry> = facts
                .defs
                .scenario
                .countries
                .ids()
                .map(|id| LegendEntry {
                    color: country_color(Some(id)),
                    label: facts.country(id).to_owned(),
                })
                .collect();
            legend.push(entry(country_color(None), "Uncolonized Frontier"));
            LensReport {
                title: "Ownership & Borders".to_owned(),
                status: facts
                    .defs
                    .scenario
                    .nodes
                    .is_empty()
                    .then(|| "No nodes in scenario".to_owned()),
                legend,
            }
        }
        MapLens::Price => {
            let good = active_price_good(facts, price_good);
            let title = match good {
                Some(id) => format!("Price: {}", facts.good(id)),
                None => "Price of Good".to_owned(),
            };
            LensReport {
                title,
                status: good.is_none().then(|| "No goods defined".to_owned()),
                legend: vec![
                    entry(price_color(-0.5), "Cheap (−35% or lower)"),
                    entry(price_color(0.0), "Near normal price"),
                    entry(price_color(0.3), "Elevated (+25% to +50%)"),
                    entry(price_color(0.6), "Dear (+50% or higher)"),
                ],
            }
        }
        MapLens::Shortage => {
            let count = facts
                .snapshot
                .owners
                .ids()
                .filter(|node| {
                    worst_shortage(facts, *node).is_some_and(|(_, v)| v >= SHORTAGE_THRESHOLD)
                })
                .count();
            let status = if facts.snapshot.markets.is_empty() {
                Some("No markets yet".to_owned())
            } else if count == 0 {
                Some("No shortages (+50% vs normal)".to_owned())
            } else {
                Some(format!("{count} node(s) with shortages"))
            };
            LensReport {
                title: "Shortage (peak good vs normal)".to_owned(),
                status,
                legend: vec![
                    entry(shortage_color(0.0), "Supplied (< +25%)"),
                    entry(shortage_color(0.35), "Tight (+25% to +50%)"),
                    entry(shortage_color(0.6), "Shortage (+50% or more)"),
                ],
            }
        }
        MapLens::FreightLoad => {
            let crowded = facts
                .snapshot
                .links
                .ids()
                .filter(|id| {
                    facts.value(Measure::LinkLoad(*id)).unwrap_or(0.0) >= CONGESTION_THRESHOLD
                })
                .count();
            let status = if facts.snapshot.links.is_empty() {
                Some("No transport links".to_owned())
            } else if crowded > 0 {
                Some(format!("{crowded} congested link(s) >= 90%"))
            } else {
                Some("No links congested (>= 90%)".to_owned())
            };
            LensReport {
                title: "Freight Load (% capacity)".to_owned(),
                status,
                legend: vec![
                    entry(load_color(0.0, 0.0), "Idle (0%)"),
                    entry(load_color(0.3, 0.0), "Active (1%–50%)"),
                    entry(load_color(0.7, 0.0), "Heavy (50%–90%)"),
                    entry(load_color(0.95, 1.0), "Congested (>= 90%)"),
                ],
            }
        }
        MapLens::StandardOfLiving => LensReport {
            title: "Standard of Living (node avg, 0–20)".to_owned(),
            status: facts
                .snapshot
                .pops
                .is_empty()
                .then(|| "No population data".to_owned()),
            legend: vec![
                entry(sol_color(2.5), "Hungry (< 5)"),
                entry(sol_color(7.5), "Struggling (5–10)"),
                entry(sol_color(12.5), "Modest (10–15)"),
                entry(sol_color(17.5), "Prosperous (15–20)"),
            ],
        },
        MapLens::Military => LensReport {
            title: lens.label().to_owned(),
            status: Some(military::status(facts)),
            legend: military::LEGEND
                .into_iter()
                .map(|(color, label)| entry(color, label))
                .collect(),
        },
    }
}

const CONTROLS: &str = "map_controls";
const LEGEND: &str = "map_legend";

/// Where the overlays were in the last frame, so that nothing worth reading is drawn under them.
pub fn overlays(ctx: &egui::Context) -> Vec<Rect> {
    let areas = [CONTROLS, LEGEND].into_iter();
    let rects = areas.map(|area| ctx.memory(|memory| memory.area_rect(Id::new(area))));
    rects.flatten().collect()
}

pub fn show_controls_overlay(ctx: &egui::Context, rect: Rect, view: &mut View<'_>) {
    let origin = rect.min + vec2(10.0, 10.0);
    egui::Area::new(Id::new(CONTROLS))
        .fixed_pos(origin)
        .constrain_to(rect)
        .show(ctx, |ui| {
            overlay_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.strong(format!("Lens: {}", view.shell.lens.label()));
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

pub fn show_legend_overlay(ctx: &egui::Context, rect: Rect, view: &View<'_>) {
    let report = lens_report(view.facts, view.shell.lens, view.shell.price_good);
    let bottom_margin = (ctx.content_rect().height() - rect.max.y) + 10.0;
    egui::Area::new(Id::new(LEGEND))
        .anchor(Align2::LEFT_BOTTOM, vec2(rect.min.x + 10.0, -bottom_margin))
        .constrain_to(rect)
        .show(ctx, |ui| {
            overlay_frame().show(ui, |ui| {
                ui.label(RichText::new(report.title).strong().small());
                if let Some(status) = report.status {
                    ui.label(RichText::new(status).weak().small());
                }
                for item in report.legend {
                    ui.horizontal(|ui| {
                        let (swatch, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
                        ui.painter()
                            .rect_filled(swatch, CornerRadius::same(2), item.color);
                        ui.label(RichText::new(item.label).small());
                    });
                }
            });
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

fn entry(color: Color32, label: &str) -> LegendEntry {
    LegendEntry {
        color,
        label: label.to_owned(),
    }
}

fn overlay_frame() -> Frame {
    Frame::new()
        .fill(Color32::from_rgba_unmultiplied(18, 22, 30, 232))
        .stroke(egui::Stroke::new(1.0_f32, Color32::from_rgb(48, 56, 70)))
        .corner_radius(CornerRadius::same(4))
        .inner_margin(egui::Margin::symmetric(8, 6))
}
