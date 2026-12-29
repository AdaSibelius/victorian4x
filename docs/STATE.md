# STATE
Snapshot, not a log. Overwrite fields; history is in git.

focus: M9b (#15) balance tuning, UX audit, and README complete on `agy/m9b-balance-readme`; Phase 1 vertical slice ready to close pending PR merge and macOS checks.
phase: Phase 1 — Vertical Slice (M0 to M9a merged; M9b in PR)
active_locks: data/, README.md, docs/ (`agy/m9b-balance-readme`)
next_issue: "#16 — Scalable World-Scale Freight Routing (Phase 2)"
next_step: Merge #15 PR and confirm macOS checks below; operator approval required to start Phase 2 (#16, Claude high-reasoning; locks `crates/sim`, `crates/cli`)
awaiting_operator: Remaining M7b (#11) and M9b (#15) macOS visual checks below

## Last Completed
- M9b (#15): Tuned `data/` (`economy.ron`, `ai.ron`, `methods.ron`, `professions.ron`, `scenario.ron`; ADR-051), wrote `README.md`, completed `D1`–`D7` / `F1`–`F11` UX audit (ADR-052). Zero `crates/` edits; save version still 8; versions 1–8 still load.
- 50-year / 20-seed idle balance (ADR-051): population `69.9%–86.4%` (`75.7%` avg) → `95.0%–98.6%` (`96.6%` avg); treasuries at credit limit `37/60` → `0/60`; owner cash share `107.3%` → `2.2%`; stalled buildings `32.7` → `9.3`; Prussia Y1 research `0.81` → `2.81` (vs Britain `3.44`).
- 10-year CLI hash (seed 42, tuned `data/`): `640f1a98137b6f23ca44d43c993ac2b7ab1d84c2b7eba3a56d344ee501910192` (`data hash: 9d57361083aaf4542f0c7e2858641f74ceb8b622a5a78df8cdf2e8e7d1c5842f`, `0.207 s` on Linux).
- M9a (#14): merged (`ee66c8c`); macOS `--stress` confirmed good (`F6` p95 CPU `3.14 ms`, GPU `3.49 ms`, target `8.3 ms`).

## macOS GUI Checks (awaiting_operator)
1. M7b `F9` (`Designs & Forces`): confirm hull-only draft shows `"A ship class needs an engine or sail rig."` and coal engine without bunker shows `"A coal-burning engine needs a coal bunker."`; queue a frigate at London and Liverpool, verify `⏶`/`⏷`/`Cancel`, run until both commission, verify `Readiness`/`Stores`/`Range (km)` and `Move to…` lock.
2. M9b tuned economy: run `cargo run --release -p app` at speed 5 for 10 years (1836–1846); verify top-bar `Treasury`, `Living Std`, `Research`, and `Unrest` stay healthier than before (no early Britain starvation or Prussia research collapse) and `F3`/`F4`/`F8` numbers open matching Inspector breakdowns.
3. M9b `F2` lenses & `⌘K`: cycle all 6 map lenses, open `⌘K`, jump to a node/screen, navigate with `⌘[`/`⌘]`, and verify `F12` p95 CPU/GPU remain `<= 8.3 ms`.

## Open problems
| problem | impact | evidence |
|---|---|---|
| `widen_full_link` picks global max-load link before checking ownership | A congested foreign link blocks an AI from widening its own links | `crates/sim/src/ai/industry.rs:169` (ADR-052) |
| Private buildings without cash never reopen | A handful of buildings stall permanently when cash hits 0 (ADR-018 #4); needs credit/bankruptcy mechanic | ~9.3/61.0 avg at 50y (was 32.7/59.4) |
| Owners count as unemployed | `capitalists`/`landowners` inflate reported unemployment rates | ADR-018/ADR-020 (`crates/sim`) |
| Rivals act deterministically across seeds | France always issues first demand on `1 Sep 1840` across seeds 0–19 (ADR-043 #2) | 20-seed telemetry |
| No bonds, save/load, country picker, or seed picker UI | Campaign always starts as Britain on seed 42; `F8` states bonds are absent | `crates/app/src/app.rs`, `treasury.rs` |
| `ui::tests::movement` expects Liverpool shipyard to finish before London | Tuned `data/scenario.ron` sets Liverpool `2` / London `1`; test should explicitly pick the yard or wait for Liverpool | `crates/app/src/ui/tests/movement.rs:56` |

## Deferred
| item | reason |
|---|---|
| Move optional `economy.ron`, `governance.ron`, `military.ron`, `diplomacy.ron`, and `ai.ron` to required in `data/` | `economy.ron` and `ai.ron` now live in `data/`; removing built-in fallbacks requires `crates/defs` |
| Figures only for what is on screen (18 ms snapshot with 144 nodes); labels out of sight; `SLICE-ONLY` Floyd-Warshall | Phase 2 `#16`/`#17` |
| Unused workspace dep `rand`; build time per link mode | `Cargo.toml` outside `#15` lock |
