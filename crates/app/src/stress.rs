//! `--stress`: the shipped scenario many times over, so that the ledgers list at least
//! [`ROWS`] rows and the frame time can be judged under that load.
//!
//! Every row is a real market, building, or pop of a running campaign, so the simulation thread,
//! the tables, and the Inspector do the work that they would do for a larger world. The map shows
//! one copy, as in a normal campaign; `Fit` shows them all.

use defs::{Defs, Id, NodeDef, NodeId, Scenario, StartBuilding, StartPop};

use crate::shell::{MapCamera, MarketsBy, Scope, Screen, ShellState};

/// What Markets, Production, and Population each list at least when they show the world.
pub const ROWS: usize = 500;

/// Copies of the map stand next to each other in rows of this many.
const PER_ROW: usize = 4;
/// Between two copies, in the units of the map.
const GAP: f64 = 60.0;

/// The world has the same countries, but each owns the same places several times. Copies are not
/// connected with each other. Rivals rest, because their demands would pause the game (ADR-048).
pub fn enlarge(mut defs: Defs) -> Defs {
    defs.ai.enabled = false;
    let copies = copies(&defs);
    let original = defs.scenario.clone();
    let [(left, right), (top, bottom)] = extent(&original);
    let (width, height) = (right - left, bottom - top);
    for copy in 1..copies {
        let shift = (
            (copy % PER_ROW) as f64 * (width + GAP),
            (copy / PER_ROW) as f64 * (height + GAP),
        );
        append(&mut defs.scenario, &original, copy, shift);
    }
    defs
}

/// The largest ledger open next to the map, and the frame times on top. The Inspector opens with
/// the first number that is clicked. `defs` is the world before it was enlarged.
pub fn shell(defs: &Defs) -> ShellState {
    let [(left, right), (top, bottom)] = extent(&defs.scenario);
    ShellState {
        map_camera: MapCamera {
            center: egui::pos2(((left + right) / 2.0) as f32, ((top + bottom) / 2.0) as f32),
            fitted: true,
            ..MapCamera::default()
        },
        docked: Some(Screen::Markets),
        markets_by: MarketsBy::Nothing,
        scope: Scope::World,
        overlay_open: true,
        ..ShellState::default()
    }
}

/// How often the scenario is needed until its shortest ledger is long enough.
fn copies(defs: &Defs) -> usize {
    let scenario = &defs.scenario;
    let markets = scenario.nodes.len() * defs.goods.len();
    let ledgers = [markets, scenario.buildings.len(), scenario.pops.len()];
    let shortest = ledgers.into_iter().min().unwrap_or_default();
    ROWS.div_ceil(shortest.max(1))
}

/// From west to east, and from north to south.
fn extent(scenario: &Scenario) -> [(f64, f64); 2] {
    let axes: [fn(&NodeDef) -> f64; 2] = [|node| node.position.0, |node| node.position.1];
    axes.map(|axis| {
        let places = scenario.nodes.iter().map(axis);
        let ends = places.map(|at| (at, at));
        let ends = ends.reduce(|(low, high), (at, _)| (low.min(at), high.max(at)));
        ends.unwrap_or_default()
    })
}

fn append(scenario: &mut Scenario, original: &Scenario, copy: usize, shift: (f64, f64)) {
    let first = scenario.nodes.len();
    let moved = |node: NodeId| {
        let id = NodeId::from_index(first + node.index());
        id.expect("a few hundred nodes can be numbered")
    };
    let number = copy + 1;
    for node in original.nodes.iter() {
        let mut node = node.clone();
        node.key = format!("{}_{number}", node.key);
        node.name = format!("{} {number}", node.name);
        node.position.0 += shift.0;
        node.position.1 += shift.1;
        scenario.nodes.push(node);
    }
    for link in original.links.iter() {
        let mut link = link.clone();
        (link.from, link.to) = (moved(link.from), moved(link.to));
        scenario.links.push(link);
    }
    let buildings = original.buildings.iter().cloned();
    scenario
        .buildings
        .extend(buildings.map(|start| StartBuilding {
            node: moved(start.node),
            ..start
        }));
    let pops = original.pops.iter().cloned();
    scenario.pops.extend(pops.map(|start| StartPop {
        node: moved(start.node),
        ..start
    }));
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn every_copy_belongs_to_whom_the_original_does_and_is_linked_within_itself() {
        let data =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/north_atlantic");
        let small = defs::load_defs(&data).expect("the shipped data is valid");
        let large = enlarge(small.clone());
        let (small, large) = (small.scenario, large.scenario);
        let nodes = small.nodes.len();
        let original = |node: NodeId| NodeId::from_index(node.index() % nodes).expect("it fits");
        for node in large.nodes.ids() {
            let control = small.nodes[original(node)].control;
            assert_eq!(large.nodes[node].control, control);
        }
        let names: BTreeSet<_> = large.nodes.iter().map(|node| &node.name).collect();
        assert_eq!(names.len(), large.nodes.len());
        for link in large.links.iter() {
            assert_eq!(link.from.index() / nodes, link.to.index() / nodes);
        }
        let starts = large.pops.iter().zip(small.pops.iter().cycle());
        for (copy, start) in starts {
            let place = original(copy.node);
            assert_eq!(
                (copy.profession, place),
                (start.profession, original(start.node))
            );
        }
    }
}
