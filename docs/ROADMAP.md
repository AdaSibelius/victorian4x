# ROADMAP
Exit criteria are observable by the operator. One phase active at a time. Remove a phase's detail once it is done.

| phase | goal | exit criteria | status |
|---|---|---|---|
| 1 | M0 Native Shell & Simulation Runner: pin the `egui`/`eframe`/`egui_extras`/`egui_plot` family, build the clean modern single-window shell (top bar, persistent map canvas, collapsible inspector slot, bottom event strip), dedicated `runner` thread (`crossbeam-channel` + `arc-swap`), and F12 frame-work-time overlay | `cargo run -p app` cold-starts in `< 1s` on Apple Silicon macOS, ticks cleanly across speeds 1–5 with responsive UI, F12 shows `<= 8.3 ms` p95 frame work time, and full gate passes | active |

## Backlog (unordered, unapproved)
- M1: `defs` schemas, North Atlantic & Channel 1836 `data/*.ron`, and `cli` deterministic `blake3` hash harness
- M2: Economy, building construction queues, pops, and capital equipment wear
- M3: Nodal freight graph, arbitrage, tariffs, congestion pricing, and link upgrades
- M4: Docked virtualized split-pane ledgers (`F3`–`F6`, `F8`), collapsible Inspector drawer, and clickable `explain_*` breakdowns
- M5: Persistent schematic map with national borders, 6 map lenses, map-to-table cross-highlighting, `⌘K` command palette, and audio cues
- M6: Politics (interest groups & laws), Research Tech Tree (`F11`), and Frontier Colonization
- M7: Aurora-style Ship & Military Designer (`F9`), shipyard build queues, and supply-drawing fleets/armies
- M8: Diplomacy, treaties, front-line warfare, naval blockades, peace-treaty conquest, and AI country loop
- M9: Balance tuning, `criterion` benchmarks, `--stress` 500-row table test, and 50-year / 20-seed stability QA
