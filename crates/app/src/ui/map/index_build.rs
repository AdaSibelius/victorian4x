//! Static spatial grid construction and importance ranking for [`super::spatial::MapIndex`].

use std::collections::{BTreeMap, BTreeSet};

use defs::{Defs, Id, LinkId, NodeId};

use super::spatial::{cell_idx, MapIndex, MAX_CELLS_PER_LINK};

pub(super) fn build_index(defs: &Defs) -> MapIndex {
    let scenario = &defs.scenario;
    let n_nodes = scenario.nodes.len();
    let n_links = scenario.links.len();

    let (mut min_x, mut max_x) = (f32::MAX, f32::MIN);
    let (mut min_y, mut max_y) = (f32::MAX, f32::MIN);
    for node in scenario.nodes.iter() {
        let (x, y) = (node.position.0 as f32, node.position.1 as f32);
        if x.is_finite() && y.is_finite() {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
    }
    if min_x > max_x {
        (min_x, max_x, min_y, max_y) = (0.0, 100.0, 0.0, 100.0);
    }
    let span = (max_x - min_x).max(max_y - min_y).max(20.0);
    let cell = (span / 48.0).max(8.0);
    let cols = (((max_x - min_x) / cell).floor() as usize + 1).max(1);
    let rows = (((max_y - min_y) / cell).floor() as usize + 1).max(1);

    let capitals: BTreeSet<NodeId> = scenario.countries.iter().map(|c| c.capital).collect();
    let mut degree = vec![0u16; n_nodes];
    let mut has_sea = vec![false; n_nodes];
    for link in scenario.links.iter() {
        degree[link.from.index()] = degree[link.from.index()].saturating_add(1);
        degree[link.to.index()] = degree[link.to.index()].saturating_add(1);
        if defs.link_modes[link.mode].sea {
            has_sea[link.from.index()] = true;
            has_sea[link.to.index()] = true;
        }
    }
    let mut node_is_port = vec![false; n_nodes];
    let mut node_has_arsenal = vec![false; n_nodes];
    let mut node_has_shipyard = vec![false; n_nodes];
    let mut bldg_count = vec![0u16; n_nodes];
    for b in &scenario.buildings {
        let idx = b.node.index();
        bldg_count[idx] = bldg_count[idx].saturating_add(1);
        match defs.buildings[b.building].key.as_str() {
            "port" => node_is_port[idx] = true,
            "arsenal" => node_has_arsenal[idx] = true,
            "shipyard" => node_has_shipyard[idx] = true,
            _ => {}
        }
    }
    let node_rank: Vec<u8> = scenario
        .nodes
        .ids()
        .map(|id| {
            let i = id.index();
            if capitals.contains(&id) {
                0
            } else if has_sea[i] || degree[i] >= 6 || bldg_count[i] >= 5 {
                1
            } else {
                2
            }
        })
        .collect();

    let mut groups: BTreeMap<(NodeId, NodeId), Vec<LinkId>> = BTreeMap::new();
    for id in scenario.links.ids() {
        let l = &scenario.links[id];
        let pair = if l.from <= l.to {
            (l.from, l.to)
        } else {
            (l.to, l.from)
        };
        groups.entry(pair).or_default().push(id);
    }
    let mut slots = vec![(0usize, 1usize); n_links];
    for ids in groups.values() {
        let count = ids.len();
        for (idx, id) in ids.iter().enumerate() {
            slots[id.index()] = (idx, count);
        }
    }

    let mut node_cells = vec![Vec::new(); cols * rows];
    for id in scenario.nodes.ids() {
        let (x, y) = (
            scenario.nodes[id].position.0 as f32,
            scenario.nodes[id].position.1 as f32,
        );
        let c = cell_idx(x, min_x, cell, cols);
        let r = cell_idx(y, min_y, cell, rows);
        node_cells[r * cols + c].push(id);
    }

    let mut link_cells = vec![Vec::new(); cols * rows];
    let mut long_links = Vec::new();
    let mut link_rank = Vec::with_capacity(n_links);
    let mut link_bounds = Vec::with_capacity(n_links);

    for id in scenario.links.ids() {
        let l = &scenario.links[id];
        let p0 = scenario.nodes[l.from].position;
        let p1 = scenario.nodes[l.to].position;
        let (lx0, lx1) = ((p0.0.min(p1.0)) as f32, (p0.0.max(p1.0)) as f32);
        let (ly0, ly1) = ((p0.1.min(p1.1)) as f32, (p0.1.max(p1.1)) as f32);
        link_bounds.push([lx0, ly0, lx1, ly1]);

        let mode = &defs.link_modes[l.mode];
        let r_from = node_rank[l.from.index()];
        let r_to = node_rank[l.to.index()];
        let rank = if (r_from == 0 && r_to == 0)
            || mode.key == "rail"
            || (mode.sea && l.level >= 2 && (r_from == 0 || r_to == 0))
        {
            0
        } else if r_from <= 1 && r_to <= 1 {
            1
        } else {
            2
        };
        link_rank.push(rank);

        let c0 = cell_idx(lx0, min_x, cell, cols);
        let c1 = cell_idx(lx1, min_x, cell, cols);
        let r0 = cell_idx(ly0, min_y, cell, rows);
        let r1 = cell_idx(ly1, min_y, cell, rows);
        if (c1 - c0 + 1) * (r1 - r0 + 1) > MAX_CELLS_PER_LINK {
            long_links.push(id);
        } else {
            for r in r0..=r1 {
                for c in c0..=c1 {
                    link_cells[r * cols + c].push(id);
                }
            }
        }
    }

    let arms_good = defs
        .goods
        .ids()
        .find(|id| defs.goods[*id].key == "arms_munitions");

    MapIndex {
        min_x,
        min_y,
        cell,
        cols,
        rows,
        node_cells,
        link_cells,
        long_links,
        slots,
        node_rank,
        link_rank,
        link_bounds,
        node_is_port,
        node_has_arsenal,
        node_has_shipyard,
        arms_good,
    }
}
