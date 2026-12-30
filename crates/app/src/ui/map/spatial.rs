//! Spatial grid index, zoom-level LOD, and frustum culling for world-scale schematic maps.

use std::sync::{Arc, Mutex};

use defs::{Defs, Id, LinkId, NodeId};
use egui::{Pos2, Rect};

use super::geometry::{curve_control, screen_to_world, world_to_screen, Hit};
use super::index_build::build_index;
use crate::shell::MapCamera;

/// Scenarios with at most this many nodes always render at full detail (no LOD culling).
const SMALL_MAP_LIMIT: usize = 200;
/// Links spanning more than this many grid cells go into the long-link list instead of every cell.
pub(super) const MAX_CELLS_PER_LINK: usize = 16;
const NODE_HIT_RADIUS: f32 = 16.0;
const LINK_HIT_DISTANCE: f32 = 9.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lod {
    /// Global/continental overview: capitals, top hubs, trunk links, country names.
    World,
    /// Regional view: hubs, ports, primary corridors, regional labels.
    Regional,
    /// Local view: all visible nodes, parallel curves, badges, and full labels.
    Local,
}

impl Lod {
    pub fn for_view(node_count: usize, zoom: f32) -> Self {
        if node_count <= SMALL_MAP_LIMIT || zoom >= 5.5 {
            Self::Local
        } else if zoom >= 1.8 {
            Self::Regional
        } else {
            Self::World
        }
    }

    pub fn max_rank(self) -> u8 {
        match self {
            Self::World => 0,
            Self::Regional => 1,
            Self::Local => 2,
        }
    }

    pub fn max_labels(self) -> usize {
        match self {
            Self::World => 36,
            Self::Regional => 48,
            Self::Local => 64,
        }
    }
}

/// Static spatial index built once per scenario definition.
pub struct MapIndex {
    pub(super) min_x: f32,
    pub(super) min_y: f32,
    pub(super) cell: f32,
    pub(super) cols: usize,
    pub(super) rows: usize,
    pub(super) node_cells: Vec<Vec<NodeId>>,
    pub(super) link_cells: Vec<Vec<LinkId>>,
    pub(super) long_links: Vec<LinkId>,
    pub slots: Vec<(usize, usize)>,
    pub node_rank: Vec<u8>,
    pub link_rank: Vec<u8>,
    pub link_bounds: Vec<[f32; 4]>,
    pub node_is_port: Vec<bool>,
    pub node_has_arsenal: Vec<bool>,
    pub node_has_shipyard: Vec<bool>,
    pub arms_good: Option<defs::GoodId>,
}

type CacheSlot = Option<(usize, usize, usize, Arc<MapIndex>)>;
static CACHE: Mutex<CacheSlot> = Mutex::new(None);

/// Fetch or build the static spatial index for `defs`.
pub fn index_for(defs: &Defs) -> Arc<MapIndex> {
    let key = (
        defs as *const Defs as usize,
        defs.scenario.nodes.len(),
        defs.scenario.links.len(),
    );
    if let Ok(guard) = CACHE.lock() {
        if let Some((ptr, n, l, ref idx)) = *guard {
            if (ptr, n, l) == key {
                return Arc::clone(idx);
            }
        }
    }
    let built = Arc::new(build_index(defs));
    if let Ok(mut guard) = CACHE.lock() {
        *guard = Some((key.0, key.1, key.2, Arc::clone(&built)));
    }
    built
}

impl MapIndex {
    /// World-space bounds of the visible viewport padded by `pad_px` screen pixels.
    pub fn frustum(camera: MapCamera, rect: Rect, pad_px: f32) -> [f32; 4] {
        let min = screen_to_world(rect.min - egui::Vec2::splat(pad_px), camera, rect);
        let max = screen_to_world(rect.max + egui::Vec2::splat(pad_px), camera, rect);
        [min.x, min.y, max.x, max.y]
    }

    /// Nodes within `bounds` whose rank is at most `max_rank`.
    pub fn visible_nodes(&self, defs: &Defs, bounds: [f32; 4], max_rank: u8) -> Vec<NodeId> {
        let (c0, c1, r0, r1) = self.cell_range(bounds);
        let mut out = Vec::new();
        for r in r0..=r1 {
            for c in c0..=c1 {
                for &id in &self.node_cells[r * self.cols + c] {
                    if self.node_rank[id.index()] > max_rank {
                        continue;
                    }
                    let (x, y) = defs.scenario.nodes[id].position;
                    let (x, y) = (x as f32, y as f32);
                    if x >= bounds[0] && x <= bounds[2] && y >= bounds[1] && y <= bounds[3] {
                        out.push(id);
                    }
                }
            }
        }
        out.sort_unstable();
        out
    }

    /// Links whose bounding box intersects `bounds` and whose rank is at most `max_rank`.
    pub fn visible_links(&self, bounds: [f32; 4], max_rank: u8) -> Vec<LinkId> {
        let (c0, c1, r0, r1) = self.cell_range(bounds);
        let mut out = Vec::new();
        for r in r0..=r1 {
            for c in c0..=c1 {
                for &id in &self.link_cells[r * self.cols + c] {
                    if self.link_rank[id.index()] <= max_rank
                        && overlaps(self.link_bounds[id.index()], bounds)
                    {
                        out.push(id);
                    }
                }
            }
        }
        for &id in &self.long_links {
            if self.link_rank[id.index()] <= max_rank
                && overlaps(self.link_bounds[id.index()], bounds)
            {
                out.push(id);
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Spatial hit-test against visible nodes first, then visible links.
    pub fn hit_test(
        &self,
        pos: Pos2,
        defs: &Defs,
        camera: MapCamera,
        rect: Rect,
        max_rank: u8,
    ) -> Option<Hit> {
        let pad = NODE_HIT_RADIUS.max(LINK_HIT_DISTANCE) / camera.zoom.max(0.05) + 4.0;
        let wp = screen_to_world(pos, camera, rect);
        let box_bounds = [wp.x - pad, wp.y - pad, wp.x + pad, wp.y + pad];
        let mut best_node: Option<(NodeId, f32)> = None;
        for id in self.visible_nodes(defs, box_bounds, max_rank) {
            let center = world_to_screen(defs.scenario.nodes[id].position, camera, rect);
            let dist = pos.distance(center);
            if dist <= NODE_HIT_RADIUS && best_node.is_none_or(|(_, d)| dist < d) {
                best_node = Some((id, dist));
            }
        }
        if let Some((node, _)) = best_node {
            return Some(Hit::Node(node));
        }
        let mut best_link: Option<(LinkId, f32)> = None;
        for id in self.visible_links(box_bounds, max_rank) {
            let def = &defs.scenario.links[id];
            let p0 = world_to_screen(defs.scenario.nodes[def.from].position, camera, rect);
            let p1 = world_to_screen(defs.scenario.nodes[def.to].position, camera, rect);
            let slot = self.slots[id.index()];
            let dist = if slot.1 <= 1 {
                point_to_segment(pos, p0, p1)
            } else {
                let ctrl = curve_control(p0, p1, slot);
                super::geometry::distance_to_curve(pos, p0, ctrl, p1)
            };
            if dist <= LINK_HIT_DISTANCE && best_link.is_none_or(|(_, d)| dist < d) {
                best_link = Some((id, dist));
            }
        }
        best_link.map(|(link, _)| Hit::Link(link))
    }

    fn cell_range(&self, bounds: [f32; 4]) -> (usize, usize, usize, usize) {
        (
            cell_idx(bounds[0], self.min_x, self.cell, self.cols),
            cell_idx(bounds[2], self.min_x, self.cell, self.cols),
            cell_idx(bounds[1], self.min_y, self.cell, self.rows),
            cell_idx(bounds[3], self.min_y, self.cell, self.rows),
        )
    }
}

pub(super) fn cell_idx(v: f32, min: f32, cell: f32, count: usize) -> usize {
    if v <= min {
        return 0;
    }
    (((v - min) / cell).floor() as usize).min(count - 1)
}

fn overlaps(a: [f32; 4], b: [f32; 4]) -> bool {
    a[2] >= b[0] && a[0] <= b[2] && a[3] >= b[1] && a[1] <= b[3]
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
