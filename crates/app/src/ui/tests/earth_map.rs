//! Full 2,500-node Earth map rendering: frustum culling, zoom-level LOD, and frame-time budget.

use std::path::Path;
use std::sync::{Arc, LazyLock};
use std::time::Instant;

use defs::{Defs, Measure, NodeId, Snapshot, TickSpeed};
use egui::{pos2, Rect};
use runner::Projector;
use sim::World;

use super::Window;
use crate::shell::{MapCamera, MapLens, ShellState};
use crate::ui::map::spatial::{index_for, Lod, MapIndex};

pub(in crate::ui) static EARTH_1836: LazyLock<Arc<Defs>> = LazyLock::new(|| {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    Arc::new(defs::load_defs(&data).expect("data/ Earth scenario is valid"))
});

pub(in crate::ui) static EARTH_SNAPSHOT: LazyLock<Snapshot> = LazyLock::new(|| {
    let world = World::new(Arc::clone(&EARTH_1836), 42);
    Projector::default().snapshot(&world, TickSpeed::Pause, None)
});

/// The same on a day on which every place `is_trading` wants some of every good.
pub(in crate::ui) fn earth_with_trade(is_trading: impl Fn(NodeId) -> bool) -> Snapshot {
    let mut snapshot = EARTH_SNAPSHOT.clone();
    for (measure, figure) in &mut snapshot.figures {
        if matches!(measure, Measure::Demand(node, _) if is_trading(*node)) {
            figure.value = 1.0;
        }
    }
    snapshot
}

#[test]
fn earth_map_frustum_culling_and_lod_reduce_draw_set_cleanly() {
    let defs = Arc::clone(&EARTH_1836);
    let idx = index_for(&defs);
    let rect = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));

    // World zoom shows only top-tier hubs & trunk links.
    let world_cam = MapCamera {
        center: pos2(0.0, -100.0),
        zoom: 0.7,
        fitted: true,
    };
    let world_lod = Lod::for_view(defs.scenario.nodes.len(), world_cam.zoom);
    assert_eq!(world_lod, Lod::World);
    let world_frustum = MapIndex::frustum(world_cam, rect, 48.0);
    let world_nodes = idx.visible_nodes(&defs, world_frustum, world_lod.max_rank());
    let world_links = idx.visible_links(world_frustum, world_lod.max_rank());
    assert!(
        world_nodes.len() < defs.scenario.nodes.len() / 5,
        "world LOD kept {} of {} nodes",
        world_nodes.len(),
        defs.scenario.nodes.len()
    );
    assert!(
        world_links.len() < defs.scenario.links.len() / 3,
        "world LOD kept {} of {} links",
        world_links.len(),
        defs.scenario.links.len()
    );

    // Local zoom centered on London frustum-culls almost the entire rest of the globe.
    let local_cam = MapCamera {
        center: pos2(0.0, -257.5),
        zoom: 12.0,
        fitted: true,
    };
    let local_lod = Lod::for_view(defs.scenario.nodes.len(), local_cam.zoom);
    assert_eq!(local_lod, Lod::Local);
    let local_frustum = MapIndex::frustum(local_cam, rect, 48.0);
    let local_nodes = idx.visible_nodes(&defs, local_frustum, local_lod.max_rank());
    assert!(
        !local_nodes.is_empty() && local_nodes.len() < defs.scenario.nodes.len() / 5,
        "local frustum kept {} nodes around London",
        local_nodes.len()
    );
}

#[test]
#[ignore = "perf: the stage `perf-app` of the perf tier runs it"]
fn earth_map_renders_all_lenses_within_frame_budget() {
    let defs = Arc::clone(&EARTH_1836);
    let snapshot = EARTH_SNAPSHOT.clone();

    // Measure across World, Regional, and Local zoom views.
    let views = [
        MapCamera {
            center: pos2(0.0, -100.0),
            zoom: 0.7,
            fitted: true,
        },
        MapCamera {
            center: pos2(40.0, -240.0),
            zoom: 2.2,
            fitted: true,
        },
        MapCamera {
            center: pos2(0.0, -257.5),
            zoom: 10.0,
            fitted: true,
        },
    ];

    let mut samples_ms = Vec::new();
    for lens in MapLens::ALL {
        for cam in views {
            let shell = ShellState {
                lens,
                docked: None,
                event_log_open: false,
                map_camera: cam,
                ..ShellState::default()
            };
            let mut window = Window {
                defs: Arc::clone(&defs),
                ..Window::new(snapshot.clone(), shell)
            };
            // Warm frame (fonts + lens cache)
            window.frame(Vec::new());
            let reps = if cfg!(not(debug_assertions)) { 3 } else { 1 };
            for _ in 0..reps {
                let start = Instant::now();
                window.frame(Vec::new());
                samples_ms.push(start.elapsed().as_secs_f64() * 1000.0);
            }
        }
    }
    samples_ms.sort_by(f64::total_cmp);
    let p95 = samples_ms[(samples_ms.len() * 95) / 100];
    let median = samples_ms[samples_ms.len() / 2];
    let max = *samples_ms.last().expect("samples");
    println!("Earth map frame work: median={median:.2} ms, p95={p95:.2} ms, max={max:.2} ms");
    // Release builds enforce the 120 fps (8.3 ms) p95 target strictly; unoptimized debug builds
    // running concurrently across all workspace tests still catch O(N^2) regressions.
    let limit_ms = if cfg!(not(debug_assertions)) {
        8.3
    } else {
        120.0
    };
    assert!(
        p95 <= limit_ms,
        "Earth map p95 frame time {p95:.2} ms exceeded {limit_ms:.1} ms"
    );
}
