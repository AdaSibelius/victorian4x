# STATE
Snapshot, not a log. Overwrite fields; history is in git.

focus: World-scale freight routing (#16) done on `claude/intelligent-meitner-hp1zx4`, in PR.
phase: Phase 2 — World Scale & Depth (operator approved the start; Phase 1 is merged, its macOS checks are open)
active_locks: crates/sim, crates/cli until the #16 PR is merged
next_issue: "#17 — Full 1836–1914 Earth Map (~2,500 Nodes, ~6,000 Links, 50 Goods)"
next_step: Merge the #16 PR, then start #17 (Gemini; locks `data/`, `crates/defs`, `crates/app`)
awaiting_operator: macOS visual checks below; approval to change line 142 of `docs/DESIGN_BRIEF.md`, which still specifies the `SLICE-ONLY` Floyd-Warshall search that #16 retired

## Last Completed
- #16: markets call for their cheapest suppliers, found by one search per good that is repaired only where something changed (ADR-053). No limit on the links of a route. Save version still 8.
- Full size (2,500 nodes, 6,000 links, 50 goods; made up in `crates/sim/tests/common/world_scale.rs`): a quiet day takes 2.7 ms and a week 0.5–0.9 s on one core of a Linux container. That keeps up with speed 2 and nearly with speed 3, not with speeds 4 and 5.
- Rivals widen their own fullest link even if a foreign one is fuller.
- 50-year / 20-seed idle balance: population `96.4%` avg (`95.6%`–`98.0%`), no treasury below zero, `9.9`/`61.8` buildings stalled.
- 10-year CLI hash (seed 42): `664633fd3dc05711fb38e48d004859c4d33425e70c661b3727166a816c6d2ce6` (`data hash: 9d57361083aaf4542f0c7e2858641f74ceb8b622a5a78df8cdf2e8e7d1c5842f`, `0.15 s` on Linux).

## macOS GUI Checks (awaiting_operator)
1. M7b `F9` (`Designs & Forces`): confirm hull-only draft shows `"A ship class needs an engine or sail rig."` and coal engine without bunker shows `"A coal-burning engine needs a coal bunker."`; queue a frigate at London and Liverpool, verify `⏶`/`⏷`/`Cancel`, run until both commission, verify `Readiness`/`Stores`/`Range (km)` and `Move to…` lock.
2. M9b tuned economy: run `cargo run --release -p app` at speed 5 for 10 years (1836–1846); verify top-bar `Treasury`, `Living Std`, `Research`, and `Unrest` stay healthier than before (no early Britain starvation or Prussia research collapse) and `F3`/`F4`/`F8` numbers open matching Inspector breakdowns.
3. M9b `F2` lenses & `⌘K`: cycle all 6 map lenses, open `⌘K`, jump to a node/screen, navigate with `⌘[`/`⌘]`, and verify `F12` p95 CPU/GPU remain `<= 8.3 ms`.

## Open problems
| problem | impact | evidence |
|---|---|---|
| A full-size week takes 0.5–0.9 s | Speeds 4 and 5 run slower than labeled once #17 ships the full map | ADR-053; `cargo bench -p sim --bench tick -- full_size` |
| The runner looks at every shipment for every link that it shows | A snapshot of a full-size world would stall; `explain_link_load` is for the Inspector only | `crates/runner/src/figures.rs:162` (outside the `#16` lock) |
| Private buildings without cash never reopen | A handful of buildings stall permanently when cash hits 0 (ADR-018 #4); needs credit/bankruptcy mechanic | ~9.9/61.8 avg at 50y |
| Owners count as unemployed | `capitalists`/`landowners` inflate reported unemployment rates | ADR-018/ADR-020 (`crates/sim`) |
| Rivals act deterministically across seeds | France always issues first demand on `1 Sep 1840` across seeds 0–19 (ADR-043 #2) | 20-seed telemetry |
| No bonds, save/load, country picker, or seed picker UI | Campaign always starts as Britain on seed 42; `F8` states bonds are absent | `crates/app/src/app.rs`, `treasury.rs` |
| `ui::tests::movement` expects Liverpool shipyard to finish before London | Tuned `data/scenario.ron` sets Liverpool `2` / London `1`; test should explicitly pick the yard or wait for Liverpool | `crates/app/src/ui/tests/movement.rs:56` |

## Deferred
| item | reason |
|---|---|
| Move optional `economy.ron`, `governance.ron`, `military.ron`, `diplomacy.ron`, and `ai.ron` to required in `data/` | `economy.ron` and `ai.ron` now live in `data/`; removing built-in fallbacks requires `crates/defs` |
| Figures only for what is on screen (18 ms snapshot with 144 nodes); labels out of sight | Phase 2 `#17` |
| Unused workspace dep `rand`; build time per link mode | `Cargo.toml` outside `#16` lock |
