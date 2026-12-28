# STATE
Snapshot, not a log. Overwrite fields; history is in git.

focus: M2 (#4) built: nodal economy, construction queues, method switches, pops, and `explain_*` in `crates/sim`; PR open
phase: Phase 1 — Vertical Slice (M0, M1a, M1b merged; M2 PR open)
active_locks: crates/defs, crates/sim (M2 PR open)
next_issue: "#5 — [M3] Freight & Trade"
next_step: Merge the M2 PR, then start #5 on branch claude/m3-freight (Recommended: Claude Code, high-reasoning tier)
awaiting_operator: On macOS, `cargo run -p cli -- --years 10 --seed 42` should print state hash `229315c72f263cfb940db480df6c7caed3ba6f0559ad4cd370395f3290e4e3a1`. The Linux gate produced it; equal hashes prove ADR-004 across platforms.

## Last Completed
- M2 (#4): ADR-017 to ADR-020. Ten years take about 0.3 s in a debug build. Saves are version 2; version 1 saves load and gain an economy.

## What to expect before freight
Every node lives on its own until #5, so the scenario declines by design: London has no farms, Manchester no cotton, Berlin no coal. Over 10 years and 20 seeds, population falls 13% and the standard of living stays near 1 of 20. With the whole scenario placed at one node, the same rules hold it between 4 and 5. Do not tune balance against today's numbers.

## Open problems
| problem | impact | evidence |
|---|---|---|
| Raw cotton covers a sixth of mill demand once freight runs | Mills at Manchester and Lille mostly idle. Cause is labor as much as level: West Africa's laborers fill 49% of its jobs. Tune in `data/` after #5: plantation level 6 (231/wk) and about 40,000 laborers there | Demand 153 + 62 = 215/wk; supply 35/wk in week 1, 71/wk if fully staffed |
| Owners save most dividends, since nothing takes investment | Money drains from workers and treasuries over decades; states reach the credit limit in 9 to 10 years in the one-node test | Balance for #8 (taxes) and #15 |
| No command cancels or reorders construction | A project whose goods never arrive blocks its node's queue | ADR-019; needed for `F4` in #6 |
| A simulation-thread crash does not wake the UI, so "Simulation stopped" appears only after the next command | The date looks frozen until a key is pressed. Matters more now that a tick has real logic | `crates/app/src/app.rs` learns of it only from a failed `send` |
| The app still simulates an empty world, and the runner cannot pass on a `WorldCommand` | The economy shows up only in `cli`; needs `crates/runner` and `crates/app` | `Defs::empty` in `crates/app/src/app.rs` |

## Deferred
| item | reason |
|---|---|
| Move the built-in `economy.ron` to `data/` and make it required | `data/` was outside the lock of #4 (ADR-017) |
| Cargo warns about unused workspace dependencies (`rand`, `criterion`) | `criterion` waits for #14; `rand` is unnecessary, since `rand_chacha` brings the generator |
| `SLICE-ONLY` Floyd-Warshall replacement | Scheduled for Phase 2 Epic `#16` after vertical slice (`#14`, `#15`) |
| Full 2,500-node Earth map, 50 goods, full tech tree, Concert of Europe | Scheduled for Phase 2 Epics `#17`–`#19` |
