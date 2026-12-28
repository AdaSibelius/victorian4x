# STATE
Snapshot, not a log. Overwrite fields; history is in git.

focus: M1b (#3) authored: all nine `data/*.ron` files for North Atlantic & Channel 1836; awaiting host-side `cargo` gate and CLI replay check (sandbox lacks crates.io access)
phase: Phase 1 — Vertical Slice (M0 and M1a merged; M1b PR open)
active_locks: data/ (PR open)
next_issue: "#4 — [M2] Economy, Construction & Pops"
next_step: Confirm `python3 scripts/verify.py` and `cli` replay locally, merge M1b PR, then start #4 on branch claude/m2-economy (Recommended: Claude Code, high-reasoning tier)
awaiting_operator: Run `cargo run -p cli -- --years 10 --seed 42 --record /tmp/r.log`, re-run with `--years 10 --seed 42`, run `--replay /tmp/r.log`, and run `python3 scripts/verify.py` on macOS (this sandbox cannot resolve index.crates.io and has no cached registry). Also confirm Mac-local `git config core.hooksPath .githooks` if not yet done.

## Last Completed
- M1b (#3): authored `data/{goods,buildings,methods,techs,components,link_modes,professions,interest_groups,scenario}.ron` (10 goods, 12 nodes, Britain first, 2 frontiers, 24 links across road/rail/canal/sea_lane, 13 buildings, 25 methods including steam & power-loom machinery upgrades, 14 techs across 3 branches, 15 components covering every `ComponentKind`, 8 professions, 6 interest groups). `cargo fmt --all -- --check` and offline Python schema/DAG/connectivity validation passed; `cargo`/`verify.py` blocked by sandbox network isolation.
- M1a (#2): merged via PR #22.

## Open problems
| problem | impact | evidence |
|---|---|---|
| A simulation-thread crash does not wake the UI, so "Simulation stopped" appears only after the next command | The date looks frozen until a key is pressed; harmless while a tick only counts days, fix before `sim` gains real logic | `crates/app/src/app.rs` learns of it only from a failed `send` |
| The app still simulates an empty world, and the runner cannot pass on a `WorldCommand` | Scenario data shows up only in `cli`; needs `crates/runner` and `crates/app` once #3 has landed | `Defs::empty` in `crates/app/src/app.rs` |
| M1b `cargo` verification not yet run on a host with `crates.io` | RON files passed strict offline validator mirroring `crates/defs`, but `load_defs` and `cli` must run locally before merge | Sandbox failed DNS for `index.crates.io` with empty `/opt/cargo/registry` |

## Deferred
| item | reason |
|---|---|
| Cargo warns about unused workspace dependencies (`rand`, `criterion`) | `criterion` waits for #14; `rand` may prove unnecessary, since `rand_chacha` brings the generator |
| `SLICE-ONLY` Floyd-Warshall replacement | Scheduled for Phase 2 Epic `#16` after vertical slice (`#14`, `#15`) |
| Full 2,500-node Earth map, 50 goods, full tech tree, Concert of Europe | Scheduled for Phase 2 Epics `#17`–`#19` |
