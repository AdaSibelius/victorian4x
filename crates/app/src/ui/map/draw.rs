//! Vector painter routines for the persistent schematic network map.

use std::collections::BTreeMap;

use defs::{CountryId, NodeId};
use egui::{vec2, Color32, Painter, Pos2, Rect, Stroke, Vec2};

use super::colors::country_color;
use super::geometry::{eval_quad, screen_to_world, world_to_screen, CURVE_SAMPLES};
use super::lenses::{LinkVisual, NodeVisual, StrokeKind};
use super::spatial::Lod;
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
    let stroke = Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(64, 78, 98, 42));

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
    [2.0_f32, 5.0, 10.0, 20.0, 50.0, 100.0, 250.0, 500.0]
        .into_iter()
        .find(|step| *step >= target)
        .unwrap_or(500.0)
}

/// Draw soft national territory halos on small abstract slices; on full-Earth maps (`> 200` nodes),
/// skip overlapping node blooms so borders stay crisp over the coastline backdrop. Returns where
/// the name of each visible country belongs.
pub fn draw_territories(
    painter: &Painter,
    facts: Facts<'_>,
    camera: MapCamera,
    rect: Rect,
    lens: MapLens,
    visible_nodes: &[NodeId],
    lod: Lod,
) -> Vec<(CountryId, Pos2)> {
    let large_map = facts.defs.scenario.nodes.len() > 200;
    let alpha = if lens == MapLens::Political { 28 } else { 14 };
    let mut centroids: BTreeMap<CountryId, (Vec2, f32)> = BTreeMap::new();
    let halo_r = match lod {
        Lod::World => (20.0 * camera.zoom).clamp(14.0, 42.0),
        Lod::Regional => (18.0 * camera.zoom).clamp(18.0, 64.0),
        Lod::Local => (16.0 * camera.zoom).clamp(24.0, 84.0),
    };
    for &node in visible_nodes {
        let Some(country) = facts.snapshot.owners[node] else {
            continue;
        };
        let pos = world_to_screen(facts.defs.scenario.nodes[node].position, camera, rect);
        if !large_map {
            let color = country_color(Some(country));
            let fill = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha);
            painter.circle_filled(pos, halo_r, fill);
            let border =
                Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha + 26);
            painter.circle_stroke(pos, halo_r, Stroke::new(1.0_f32, border));
        }
        let entry = centroids.entry(country).or_insert((Vec2::ZERO, 0.0));
        entry.0 += pos.to_vec2();
        entry.1 += 1.0;
    }
    let label_shift = if large_map { -18.0 } else { -halo_r * 0.55 };
    let of_country = |(country, (sum, count)): (CountryId, (Vec2, f32))| {
        let center = (sum / count).to_pos2() + vec2(0.0, label_shift);
        (country, center)
    };
    centroids.into_iter().map(of_country).collect()
}

/// Geometry and styling options for rendering one transport link.
pub struct LinkDraw {
    pub p0: Pos2,
    pub ctrl: Pos2,
    pub p1: Pos2,
    pub highlighted: bool,
    pub hovered: bool,
    pub straight: bool,
    pub lod: Lod,
    pub dense: bool,
}

/// Render one transport link with mode styling, LOD simplification, and highlight halo.
pub fn draw_link(painter: &Painter, link: &LinkDraw, visual: &LinkVisual) {
    let (p0, ctrl, p1) = (link.p0, link.ctrl, link.p1);
    let (highlighted, hovered, straight, lod, dense) = (
        link.highlighted,
        link.hovered,
        link.straight,
        link.lod,
        link.dense,
    );
    if (lod == Lod::World || (dense && straight)) && !highlighted && !hovered {
        let (alpha, width) = if lod == Lod::World {
            (visual.color.a().min(150), visual.width.min(1.8))
        } else {
            (visual.color.a(), visual.width)
        };
        let color = Color32::from_rgba_unmultiplied(
            visual.color.r(),
            visual.color.g(),
            visual.color.b(),
            alpha,
        );
        painter.line_segment([p0, p1], Stroke::new(width, color));
        return;
    }

    if straight && matches!(visual.style, StrokeKind::Solid | StrokeKind::RailDouble) {
        if highlighted || hovered {
            painter.line_segment(
                [p0, p1],
                Stroke::new(visual.width + 5.0, glow_color(highlighted)),
            );
        }
        if visual.style == StrokeKind::RailDouble {
            painter.line_segment(
                [p0, p1],
                Stroke::new(visual.width + 2.0, Color32::from_rgb(20, 24, 30)),
            );
        }
        painter.line_segment([p0, p1], Stroke::new(visual.width, visual.color));
        return;
    }

    let samples = if straight {
        1
    } else if lod == Lod::Regional || dense {
        4
    } else {
        CURVE_SAMPLES
    };
    let pts: Vec<Pos2> = (0..=samples)
        .map(|i| eval_quad(p0, ctrl, p1, i as f32 / samples as f32))
        .collect();

    if highlighted || hovered {
        painter.add(egui::Shape::line(
            pts.clone(),
            Stroke::new(visual.width + 5.0, glow_color(highlighted)),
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
        StrokeKind::Dashed if lod == Lod::Regional || dense => {
            painter.add(egui::Shape::line(
                pts,
                Stroke::new(visual.width.min(1.5), visual.color),
            ));
        }
        StrokeKind::Dashed => draw_dashed(painter, &pts, visual.width, visual.color, 7.0, 5.0),
        StrokeKind::SeaDashed if lod == Lod::Regional || dense => {
            painter.add(egui::Shape::line(
                pts,
                Stroke::new(visual.width.min(1.5), visual.color),
            ));
        }
        StrokeKind::SeaDashed => draw_dashed(painter, &pts, visual.width, visual.color, 11.0, 7.0),
    }
}

fn glow_color(highlighted: bool) -> Color32 {
    if highlighted {
        Color32::from_rgba_unmultiplied(
            HIGHLIGHT_GOLD.r(),
            HIGHLIGHT_GOLD.g(),
            HIGHLIGHT_GOLD.b(),
            180,
        )
    } else {
        Color32::from_rgba_unmultiplied(230, 238, 250, 110)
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

/// Render a node marker, capital/frontier glyph, and selection ring.
pub fn draw_node(
    painter: &Painter,
    pos: Pos2,
    visual: &NodeVisual,
    highlighted: bool,
    hovered: bool,
    lod: Lod,
) {
    let radius = node_radius_lod(visual, lod);
    if highlighted || hovered {
        let ring = if highlighted {
            HIGHLIGHT_GOLD
        } else {
            Color32::from_rgb(230, 238, 250)
        };
        painter.circle_stroke(pos, radius + 4.5, Stroke::new(2.2_f32, ring));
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
            Stroke::new(1.5_f32, visual.ring),
        ));
    } else {
        painter.circle_filled(pos, radius, visual.fill);
        if lod == Lod::Local || visual.is_capital || highlighted || hovered {
            painter.circle_stroke(pos, radius, Stroke::new(1.8_f32, visual.ring));
        }
        if visual.is_capital {
            painter.circle_filled(
                pos,
                (radius * 0.3).max(2.0),
                Color32::from_rgb(252, 236, 178),
            );
        }
    }
}

pub fn node_radius_lod(visual: &NodeVisual, lod: Lod) -> f32 {
    match (lod, visual.is_capital) {
        (Lod::World, true) => 6.0,
        (Lod::World, false) => 3.8,
        (Lod::Regional, true) => 8.0,
        (Lod::Regional, false) => 5.5,
        (Lod::Local, true) => 11.0,
        (Lod::Local, false) => 8.5,
    }
}
