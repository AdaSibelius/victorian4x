# STATE
Snapshot, not a log. Overwrite fields; history is in git.

focus: M1a (#2) complete: typed IDs, validated definition files, seeded `sim::World`, versioned saves and command logs, headless `cli`
phase: Phase 1 — Vertical Slice (M0 and M1a complete)
active_locks: none
next_issue: "#3 — [M1b] North Atlantic & Channel 1836 Scenario Data (data/*.ron)"
next_step: Merge the M1a pull request, then author `data/*.ron` on branch agy/m1b-scenario-data (Recommended: Gemini, balanced or fast tier)
awaiting_operator: Confirm Mac-local `git config core.hooksPath .githooks` and Claude Code trust prompt if not yet done

## Last Completed
- M1a (#2): repeated `cli` runs and command-log replay give the same state hash. File shapes are in `crates/defs/src/content/schema.rs` and `scenario.rs`, with a complete example in `crates/defs/tests/fixtures/valid/`.

## Open problems
| problem | impact | evidence |
|---|---|---|
| A simulation-thread crash does not wake the UI, so "Simulation stopped" appears only after the next command | The date looks frozen until a key is pressed; harmless while a tick only counts days, fix before `sim` gains real logic | `crates/app/src/app.rs` learns of it only from a failed `send` |
| The app still simulates an empty world, and the runner cannot pass on a `WorldCommand` | Scenario data shows up only in `cli`; needs `crates/runner` and `crates/app` once #3 has landed | `Defs::empty` in `crates/app/src/app.rs` |

## Deferred
| item | reason |
|---|---|
| Cargo warns about unused workspace dependencies (`rand`, `criterion`) | `criterion` waits for #14; `rand` may prove unnecessary, since `rand_chacha` brings the generator |
| `SLICE-ONLY` Floyd-Warshall replacement | Scheduled for Phase 2 Epic `#16` after vertical slice (`#14`, `#15`) |
| Full 2,500-node Earth map, 50 goods, full tech tree, Concert of Europe | Scheduled for Phase 2 Epics `#17`–`#19` |
