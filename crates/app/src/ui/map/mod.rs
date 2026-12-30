//! Persistent schematic network map canvas with pan/zoom, 6 lenses, legends, and cross-highlighting.

mod annotate;
mod coastlines;
mod colors;
mod draw;
pub mod geometry;
mod index_build;
mod labels;
pub mod legend;
mod lens_cache;
pub mod lenses;
mod link_lenses;
pub mod military;
pub mod spatial;

use defs::Id as _;
use egui::{Align2, Frame, Id, Rect, Sense};

use crate::facts::numbers::rounded;
use crate::facts::Facts;
use crate::shell::{MapCamera, MapLens};
use crate::ui::view::View;
use annotate::{DrawnLink, DrawnNode};
use draw::LinkDraw;
use geometry::Hit;
use spatial::Lod;

pub fn show(ctx: &egui::Context, view: &mut View<'_>) {
    puffin::profile_function!();
    let fill = ctx.style().visuals.extreme_bg_color;
    egui::CentralPanel::default()
        .frame(Frame::new().fill(fill))
        .show(ctx, |ui| {
            let (rect, response) =
                ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
            if !view.shell.map_camera.fitted {
                geometry::fit_camera(&mut view.shell.map_camera, view.facts, rect);
            }
            handle_navigation(ui, &response, &mut view.shell.map_camera, rect);

            let painter = ui.painter_at(rect);
            if view.facts.defs.scenario.nodes.len() > 200 {
                coastlines::draw_coastlines(&painter, view.shell.map_camera, rect, fill);
            }
            draw::draw_grid(&painter, rect, view.shell.map_camera);

            if view.facts.defs.scenario.nodes.is_empty() {
                painter.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    "No map nodes in this scenario.",
                    egui::FontId::proportional(14.0),
                    ui.visuals().weak_text_color(),
                );
            } else {
                render_network(ui, &painter, &response, rect, view);
            }

            legend::show_controls_overlay(ctx, rect, view);
            legend::show_legend_overlay(ctx, rect, view);
        });
}

fn handle_navigation(ui: &egui::Ui, response: &egui::Response, camera: &mut MapCamera, rect: Rect) {
    if response.dragged() {
        camera.center -= response.drag_delta() / camera.zoom.max(0.01);
    }
    if response.hovered() {
        let scroll = ui.input(|input| input.smooth_scroll_delta.y);
        if scroll.abs() > 0.01 {
            let factor = (1.0 + scroll * 0.0025).clamp(0.7, 1.4);
            let anchor = response.hover_pos().unwrap_or(rect.center());
            geometry::zoom_at(camera, rect, anchor, factor);
        }
    }
}

fn render_network(
    ui: &egui::Ui,
    painter: &egui::Painter,
    response: &egui::Response,
    rect: Rect,
    view: &mut View<'_>,
) {
    let facts = view.facts;
    let camera = view.shell.map_camera;
    let lens = view.shell.lens;
    let price_good = view.shell.price_good;
    let selected = view.shell.selection.map(|s| s.subject);

    let index = spatial::index_for(facts.defs);
    let lod = Lod::for_view(facts.defs.scenario.nodes.len(), camera.zoom);
    let max_rank = lod.max_rank();
    let frustum = spatial::MapIndex::frustum(camera, rect, 48.0);

    let visible_nodes = index.visible_nodes(facts.defs, frustum, max_rank);
    let visible_links = index.visible_links(frustum, max_rank);

    let countries = draw::draw_territories(painter, facts, camera, rect, lens, &visible_nodes, lod);

    let hit = response
        .hover_pos()
        .and_then(|pos| index.hit_test(pos, facts.defs, camera, rect, max_rank));

    let dense_links = visible_links.len() > 160;
    let mut links = Vec::with_capacity(visible_links.len());
    for link in visible_links {
        let def = &facts.defs.scenario.links[link];
        let p0 =
            geometry::world_to_screen(facts.defs.scenario.nodes[def.from].position, camera, rect);
        let p1 =
            geometry::world_to_screen(facts.defs.scenario.nodes[def.to].position, camera, rect);
        let slot = index.slots[link.index()];
        let ctrl = geometry::curve_control(p0, p1, slot);
        let visual = lenses::link_visual(facts, lens, link);
        let highlighted = selected.is_some_and(|sub| sub.highlights_link(facts, link));
        let hovered = matches!(hit, Some(Hit::Link(id)) if id == link);
        draw::draw_link(
            painter,
            &LinkDraw {
                p0,
                ctrl,
                p1,
                highlighted,
                hovered,
                straight: slot.1 <= 1,
                lod,
                dense: dense_links,
            },
            &visual,
        );
        links.push(DrawnLink {
            curve: [p0, ctrl, p1],
            visual,
        });
    }

    let mut nodes = Vec::with_capacity(visible_nodes.len());
    for node in visible_nodes {
        let pos = geometry::world_to_screen(facts.defs.scenario.nodes[node].position, camera, rect);
        let visual = lenses::node_visual(facts, lens, price_good, node);
        let highlighted = selected.is_some_and(|sub| sub.highlights_node(facts, node));
        let hovered = matches!(hit, Some(Hit::Node(id)) if id == node);
        draw::draw_node(painter, pos, &visual, highlighted, hovered, lod);
        nodes.push(DrawnNode {
            name: facts.node(node),
            at: pos,
            visual,
            priority: index.node_rank[node.index()],
        });
    }
    annotate::annotate(painter, facts, rect, &nodes, &links, countries, lod);

    if let Some(hit) = hit {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        if response.clicked() {
            match hit {
                Hit::Node(node) => {
                    view.shell
                        .select(lenses::node_visual(facts, lens, price_good, node).click_target);
                }
                Hit::Link(link) => {
                    view.shell
                        .select(lenses::link_visual(facts, lens, link).click_target);
                }
            }
        } else if response.hovered() {
            show_hover_tooltip(ui.ctx(), hit, facts, lens, price_good);
        }
    }
}

fn show_hover_tooltip(
    ctx: &egui::Context,
    hit: Hit,
    facts: Facts<'_>,
    lens: MapLens,
    price_good: Option<defs::GoodId>,
) {
    // One for each place, because egui wraps a tooltip to the width it had before.
    let tip_id = Id::new(("map_tip", hit));
    egui::Tooltip::always_open(
        ctx.clone(),
        egui::LayerId::new(egui::Order::Tooltip, tip_id),
        tip_id,
        egui::PopupAnchor::Pointer,
    )
    .show(|ui| match hit {
        Hit::Node(node) => {
            let visual = lenses::node_visual(facts, lens, price_good, node);
            ui.strong(facts.node(node));
            let owner =
                facts.snapshot.owners[node].map_or("Uncolonized Frontier", |c| facts.country(c));
            ui.weak(owner);
            if let Some(measure) = visual.tooltip_measure {
                if let Some(value) = facts.value(measure) {
                    ui.label(format!(
                        "{}: {}",
                        facts.measure(measure),
                        rounded(measure, value)
                    ));
                }
            }
            if let Some(note) = visual.tooltip_note {
                ui.weak(note);
            }
        }
        Hit::Link(link) => {
            let visual = lenses::link_visual(facts, lens, link);
            ui.strong(facts.link(link));
            if let Some(measure) = visual.tooltip_measure {
                if let Some(value) = facts.value(measure) {
                    ui.label(format!(
                        "{}: {}",
                        facts.measure(measure),
                        rounded(measure, value)
                    ));
                }
            }
        }
    });
}
