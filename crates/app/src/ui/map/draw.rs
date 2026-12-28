//! Vector painter routines for the persistent schematic network map.

use std::collections::BTreeMap;

use defs::CountryId;
use egui::{vec2, Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Stroke, Vec2};

use super::colors::country_color;
use super::geometry::{eval_quad, screen_to_world, world_to_screen, CURVE_SAMPLES};
use super::lenses::{LinkVisual, NodeVisual, StrokeKind};
use crate::facts::Facts;
use crate::shell::{MapCamera, MapLens};

const HIGHLIGHT_GOLD: Color32 = Color32::from_rgb(252, 212, 92);

/// Draw a clean schematic coordinate graticule that tracks pan and zoom.
pub fn draw_grid(painter: &Painter, rect: Rect, camera: MapCamera) {
    let step_world = choose_grid_step(camera.zoom);
    if step_world * camera.zoom < 12.0 {
        return;
    }
    let min_w = screen_to_world(rect.min, camera, rect);
    let max_w = screen_to_world(rect.max, camera, rect);
    let stroke = Stroke::new(1.0_f32, Color32::from_rgb(28, 34, 44));

    let mut x = (min_w.x / step_world).floor() * step_world;
    while x <= max_w.x {
        let sx = world_to_screen((f64::from(x), 0.0), camera, rect).x;
        painter.vline(sx, rect.y_range(), stroke);
        x += step_world;
    }
    let mut y = (min_w.y / step_world).floor() * step_world;
    while y <= max_w.y {
        let sy = world_to_screen((0.0, f64::from(y)), camera, rect).y;
        painter.hline(rect.x_range(), sy, stroke);
        y += step_world;
    }
}

fn choose_grid_step(zoom: f32) -> f32 {
    let target = 64.0 / zoom.max(0.05);
    [2.0_f32, 5.0, 10.0, 20.0, 50.0, 100.0, 250.0]
        .into_iter()
        .find(|step| *step >= target)
        .unwrap_or(250.0)
}

/// Draw soft national territory halos and country watermarks behind node clusters.
pub fn draw_territories(
    painter: &Painter,
    facts: Facts<'_>,
    camera: MapCamera,
    rect: Rect,
    lens: MapLens,
) {
    let alpha = if lens == MapLens::Political { 28 } else { 14 };
    let mut centroids: BTreeMap<CountryId, (Vec2, f32)> = BTreeMap::new();
    let halo_r = (16.0 * camera.zoom).clamp(24.0, 84.0);
    for node in facts.defs.scenario.nodes.ids() {
        let Some(country) = facts.snapshot.owners[node] else {
            continue;
        };
        let pos = world_to_screen(facts.defs.scenario.nodes[node].position, camera, rect);
        let color = country_color(Some(country));
        let fill = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha);
        let border = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha + 26);
        painter.circle_filled(pos, halo_r, fill);
        painter.circle_stroke(pos, halo_r, Stroke::new(1.0_f32, border));
        let entry = centroids.entry(country).or_insert((Vec2::ZERO, 0.0));
        entry.0 += pos.to_vec2();
        entry.1 += 1.0;
    }
    let font = FontId::proportional(13.0);
    for (country, (sum, count)) in centroids {
        let center = (sum / count).to_pos2() + vec2(0.0, -halo_r * 0.55);
        let color = country_color(Some(country));
        let tint = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 150);
        painter.text(
            center,
            Align2::CENTER_CENTER,
            facts.country(country).to_uppercase(),
            font.clone(),
            tint,
        );
    }
}

/// Render one transport link with mode styling, highlight halo, and an optional badge on it.
pub fn draw_link(
    painter: &Painter,
    p0: Pos2,
    ctrl: Pos2,
    p1: Pos2,
    visual: &LinkVisual,
    highlighted: bool,
    hovered: bool,
) {
    let pts: Vec<Pos2> = (0..=CURVE_SAMPLES)
        .map(|i| eval_quad(p0, ctrl, p1, i as f32 / CURVE_SAMPLES as f32))
        .collect();

    if highlighted || hovered {
        let glow = if highlighted {
            Color32::from_rgba_unmultiplied(
                HIGHLIGHT_GOLD.r(),
                HIGHLIGHT_GOLD.g(),
                HIGHLIGHT_GOLD.b(),
                180,
            )
        } else {
            Color32::from_rgba_unmultiplied(230, 238, 250, 110)
        };
        painter.add(egui::Shape::line(
            pts.clone(),
            Stroke::new(visual.width + 5.0, glow),
        ));
    }

    match visual.style {
        StrokeKind::Solid => {
            painter.add(egui::Shape::line(
                pts,
                Stroke::new(visual.width, visual.color),
            ));
        }
        StrokeKind::RailDouble => {
            painter.add(egui::Shape::line(
                pts.clone(),
                Stroke::new(visual.width + 2.0, Color32::from_rgb(20, 24, 30)),
            ));
            painter.add(egui::Shape::line(
                pts,
                Stroke::new(visual.width, visual.color),
            ));
        }
        StrokeKind::Dashed => draw_dashed(painter, &pts, visual.width, visual.color, 7.0, 5.0),
        StrokeKind::SeaDashed => draw_dashed(painter, &pts, visual.width, visual.color, 11.0, 7.0),
    }

    if let Some(badge) = &visual.badge {
        let place = eval_quad(p0, ctrl, p1, visual.badge_at);
        draw_pill(
            painter,
            place,
            badge,
            FontId::monospace(10.5),
            Color32::from_rgb(240, 245, 252),
            Color32::from_rgba_unmultiplied(16, 20, 28, 220),
        );
    }
}

fn draw_dashed(painter: &Painter, pts: &[Pos2], width: f32, color: Color32, dash: f32, gap: f32) {
    let stroke = Stroke::new(width, color);
    let mut drawing = true;
    let mut remaining = dash;
    for pair in pts.windows(2) {
        let mut cursor = pair[0];
        let target = pair[1];
        let mut seg_left = cursor.distance(target);
        if seg_left < 1e-4 {
            continue;
        }
        let dir = (target - cursor) / seg_left;
        while seg_left > 1e-4 {
            let take = seg_left.min(remaining);
            let next = cursor + dir * take;
            if drawing {
                painter.line_segment([cursor, next], stroke);
            }
            cursor = next;
            seg_left -= take;
            remaining -= take;
            if remaining <= 1e-4 {
                drawing = !drawing;
                remaining = if drawing { dash } else { gap };
            }
        }
    }
}

/// Render a node marker, capital/frontier glyph, selection ring, name label, and lens badge.
pub fn draw_node(
    painter: &Painter,
    pos: Pos2,
    name: &str,
    visual: &NodeVisual,
    highlighted: bool,
    hovered: bool,
) {
    let radius = if visual.is_capital { 11.0 } else { 8.5 };
    if highlighted || hovered {
        let ring = if highlighted {
            HIGHLIGHT_GOLD
        } else {
            Color32::from_rgb(230, 238, 250)
        };
        painter.circle_stroke(pos, radius + 5.0, Stroke::new(2.5_f32, ring));
    }

    if visual.is_frontier {
        let diamond = vec![
            pos + vec2(0.0, -radius - 1.0),
            pos + vec2(radius + 1.0, 0.0),
            pos + vec2(0.0, radius + 1.0),
            pos + vec2(-radius - 1.0, 0.0),
        ];
        painter.add(egui::Shape::convex_polygon(
            diamond,
            visual.fill,
            Stroke::new(2.0_f32, visual.ring),
        ));
    } else {
        painter.circle_filled(pos, radius, visual.fill);
        painter.circle_stroke(pos, radius, Stroke::new(2.0_f32, visual.ring));
        if visual.is_capital {
            painter.circle_filled(pos, 3.2, Color32::from_rgb(252, 236, 178));
        }
    }

    let label_pos = pos + vec2(0.0, -radius - 11.0);
    draw_pill(
        painter,
        label_pos,
        name,
        FontId::proportional(12.5),
        Color32::from_rgb(236, 241, 248),
        Color32::from_rgba_unmultiplied(15, 19, 26, 215),
    );
    if let Some(badge) = &visual.badge {
        let badge_pos = pos + vec2(0.0, radius + 12.0);
        draw_pill(
            painter,
            badge_pos,
            badge,
            FontId::monospace(10.5),
            Color32::from_rgb(228, 234, 244),
            Color32::from_rgba_unmultiplied(20, 25, 34, 225),
        );
    }
}

fn draw_pill(painter: &Painter, center: Pos2, text: &str, font: FontId, fg: Color32, bg: Color32) {
    let galley = painter.layout_no_wrap(text.to_owned(), font, fg);
    let pad = vec2(5.0, 2.0);
    let rect = Rect::from_center_size(center, galley.size() + pad * 2.0);
    painter.rect_filled(rect, CornerRadius::same(3), bg);
    painter.galley(rect.min + pad, galley, fg);
}
