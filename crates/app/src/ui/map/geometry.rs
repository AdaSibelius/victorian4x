//! Camera projection, parallel-link Bezier curves, and map hit-testing.

use std::collections::BTreeMap;

use defs::{LinkId, NodeId};
use egui::{pos2, vec2, Pos2, Rect};

use crate::facts::Facts;
use crate::shell::MapCamera;

pub const MIN_ZOOM: f32 = 0.6;
pub const MAX_ZOOM: f32 = 24.0;
pub const CURVE_SAMPLES: usize = 12;
const PARALLEL_SPREAD: f32 = 22.0;
const NODE_HIT_RADIUS: f32 = 16.0;
const LINK_HIT_DISTANCE: f32 = 9.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Hit {
    Node(NodeId),
    Link(LinkId),
}

/// Convert scenario world coordinates (`x` east, `y` south) to screen points.
pub fn world_to_screen(world: (f64, f64), camera: MapCamera, rect: Rect) -> Pos2 {
    let offset = vec2(
        world.0 as f32 - camera.center.x,
        world.1 as f32 - camera.center.y,
    ) * camera.zoom;
    rect.center() + offset
}

/// Convert a screen point back to scenario world coordinates.
pub fn screen_to_world(screen: Pos2, camera: MapCamera, rect: Rect) -> Pos2 {
    let offset = (screen - rect.center()) / camera.zoom.max(0.01);
    camera.center + offset
}

/// Fit camera so every node sits comfortably inside `rect`.
pub fn fit_camera(camera: &mut MapCamera, facts: Facts<'_>, rect: Rect) {
    let nodes = &facts.defs.scenario.nodes;
    if nodes.is_empty() || rect.width() < 20.0 || rect.height() < 20.0 {
        camera.center = Pos2::ZERO;
        camera.zoom = 4.0;
        camera.fitted = true;
        return;
    }
    let (mut min_x, mut max_x) = (f64::MAX, f64::MIN);
    let (mut min_y, mut max_y) = (f64::MAX, f64::MIN);
    for id in nodes.ids() {
        let (x, y) = nodes[id].position;
        if x.is_finite() && y.is_finite() {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
    }
    if min_x > max_x {
        camera.center = Pos2::ZERO;
        camera.zoom = 4.0;
        camera.fitted = true;
        return;
    }
    let span_x = (max_x - min_x).max(20.0) as f32;
    let span_y = (max_y - min_y).max(20.0) as f32;
    let usable = vec2(
        (rect.width() - 160.0).max(80.0),
        (rect.height() - 140.0).max(80.0),
    );
    camera.center = pos2(
        ((min_x + max_x) * 0.5) as f32,
        ((min_y + max_y) * 0.5) as f32,
    );
    camera.zoom = (usable.x / span_x)
        .min(usable.y / span_y)
        .clamp(MIN_ZOOM, MAX_ZOOM);
    camera.fitted = true;
}

/// Scale zoom while preserving the world coordinate beneath `anchor_screen`.
pub fn zoom_at(camera: &mut MapCamera, rect: Rect, anchor_screen: Pos2, factor: f32) {
    let before = screen_to_world(anchor_screen, *camera, rect);
    camera.zoom = (camera.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
    let after = screen_to_world(anchor_screen, *camera, rect);
    camera.center += before - after;
}

/// Group parallel links between the same unordered node pair so curves fan apart cleanly.
pub fn parallel_slots(facts: Facts<'_>) -> BTreeMap<LinkId, (usize, usize)> {
    let mut groups: BTreeMap<(NodeId, NodeId), Vec<LinkId>> = BTreeMap::new();
    for id in facts.defs.scenario.links.ids() {
        let def = &facts.defs.scenario.links[id];
        let key = if def.from <= def.to {
            (def.from, def.to)
        } else {
            (def.to, def.from)
        };
        groups.entry(key).or_default().push(id);
    }
    let mut slots = BTreeMap::new();
    for ids in groups.values() {
        let count = ids.len();
        for (index, id) in ids.iter().enumerate() {
            slots.insert(*id, (index, count));
        }
    }
    slots
}

/// Control point for a quadratic Bezier connecting two node screen positions.
pub fn curve_control(from: Pos2, to: Pos2, slot: (usize, usize)) -> Pos2 {
    let mid = from.lerp(to, 0.5);
    let (index, count) = slot;
    if count <= 1 {
        return mid;
    }
    let dir = (to - from).normalized();
    let normal = vec2(-dir.y, dir.x);
    let centered = index as f32 - (count as f32 - 1.0) * 0.5;
    mid + normal * (centered * PARALLEL_SPREAD)
}

/// Evaluate quadratic Bezier at `t` in `0..=1`.
pub fn eval_quad(p0: Pos2, ctrl: Pos2, p1: Pos2, t: f32) -> Pos2 {
    let u = 1.0 - t;
    pos2(
        u * u * p0.x + 2.0 * u * t * ctrl.x + t * t * p1.x,
        u * u * p0.y + 2.0 * u * t * ctrl.y + t * t * p1.y,
    )
}

/// Hit-test nodes first (higher priority), then curved links within screen pixel threshold.
pub fn hit_test(
    pos: Pos2,
    facts: Facts<'_>,
    camera: MapCamera,
    rect: Rect,
    slots: &BTreeMap<LinkId, (usize, usize)>,
) -> Option<Hit> {
    let mut best_node: Option<(NodeId, f32)> = None;
    for node in facts.defs.scenario.nodes.ids() {
        let center = world_to_screen(facts.defs.scenario.nodes[node].position, camera, rect);
        let dist = pos.distance(center);
        if dist <= NODE_HIT_RADIUS && best_node.is_none_or(|(_, d)| dist < d) {
            best_node = Some((node, dist));
        }
    }
    if let Some((node, _)) = best_node {
        return Some(Hit::Node(node));
    }
    let mut best_link: Option<(LinkId, f32)> = None;
    for link in facts.defs.scenario.links.ids() {
        let def = &facts.defs.scenario.links[link];
        let p0 = world_to_screen(facts.defs.scenario.nodes[def.from].position, camera, rect);
        let p1 = world_to_screen(facts.defs.scenario.nodes[def.to].position, camera, rect);
        let ctrl = curve_control(p0, p1, slots[&link]);
        let dist = distance_to_curve(pos, p0, ctrl, p1);
        if dist <= LINK_HIT_DISTANCE && best_link.is_none_or(|(_, d)| dist < d) {
            best_link = Some((link, dist));
        }
    }
    best_link.map(|(link, _)| Hit::Link(link))
}

fn distance_to_curve(point: Pos2, p0: Pos2, ctrl: Pos2, p1: Pos2) -> f32 {
    let mut best = f32::MAX;
    let mut prev = p0;
    for step in 1..=CURVE_SAMPLES {
        let curr = eval_quad(p0, ctrl, p1, step as f32 / CURVE_SAMPLES as f32);
        best = best.min(point_to_segment(point, prev, curr));
        prev = curr;
    }
    best
}

fn point_to_segment(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    let len_sq = ab.length_sq();
    if len_sq < 1e-6 {
        return p.distance(a);
    }
    let t = ((p - a).dot(ab) / len_sq).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}
