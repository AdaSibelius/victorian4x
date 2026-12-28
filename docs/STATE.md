# STATE
Snapshot, not a log. Overwrite fields; history is in git.

focus: M3 (#5) built: freight, arbitrage, tariffs, congestion, link upgrades, and their `explain_*` in `crates/sim`; PR open
phase: Phase 1 — Vertical Slice (M0, M1a, M1b, M2 merged; M3 PR open)
active_locks: crates/defs, crates/sim (M3 PR open)
next_issue: "#6 — [M4]"
next_step: Merge the M3 PR, then start #6 on branch claude/m4-ledgers (Recommended: Claude Code, high-reasoning tier)
awaiting_operator: On macOS, `cargo run -p cli -- --years 10 --seed 42` should print state hash `48ad14a82bb03ab1c07f2cab826b5037c710a41e0bac08bc4ed92458fe9d1dea`. The Linux gate produced it; equal hashes prove ADR-004 across platforms.

## Last Completed
- M3 (#5): ADR-021 to ADR-023. Ten years take about 0.8 s in a debug build. Saves are version 3; version 1 and 2 saves load and start trading.

## The scenario with freight
Ten years, 20 seeds: population falls 5.7% (5.5% to 5.9%; 13% before freight) and the standard of living averages 4.1 of 20 (3.7 to 4.5; near 1 before). About 219,000 tons are shipped and £111,000 of tariffs paid. Most links stay far below 90% load, so congestion shows only in tests with smaller capacities.

## Open problems
| problem | impact | evidence |
|---|---|---|
| Too little grain | Main cause of the population decline. Tune farms and laborers in `data/` | Week 1: 347/wk made, 972/wk wanted (36%). Farms are 60% to 90% staffed |
| Raw cotton covers about a fifth of what the mills can use | Mills at Manchester and Lille mostly idle. All cotton is shipped, so growing it is the limit: West Africa's laborers fill about half its jobs. Tune in `data/`: plantation level 6 (231/wk) and about 40,000 laborers there | Mills use 153 + 62 = 215/wk; supply is 35/wk in week 1, 39 after two years, 45 after ten |
| A private building without cash never reopens | 7 to 9 of 43 buildings end that way. Coal falls from 550/wk to about 70: idle mills want little, the glut ruins mines, and they stay shut. The rule dates from #4 | ADR-018 point 4; needs credit or bankruptcy, so an operator decision |
| Owners save most dividends, since nothing takes investment | Money drains from workers and treasuries over decades; states reach the credit limit in 9 to 10 years in the one-node test | Balance for #8 (taxes) and #15 |
| No command cancels or reorders construction | A project whose goods never arrive blocks its node's queue | ADR-019; applies to link upgrades too; needed for `F4` in #6 |
| A simulation-thread crash does not wake the UI, so "Simulation stopped" appears only after the next command | The date looks frozen until a key is pressed. Matters more now that a tick has real logic | `crates/app/src/app.rs` learns of it only from a failed `send` |
| The app still simulates an empty world, and the runner cannot pass on a `WorldCommand` | The economy and freight show up only in `cli`, which submits no commands; needs `crates/runner` and `crates/app` | `Defs::empty` in `crates/app/src/app.rs` |

## Deferred
| item | reason |
|---|---|
| Move the built-in `economy.ron` to `data/` and make it required | `data/` was outside the locks of #4 and #5 (ADR-017) |
| Build time per link mode | A flat `link_upgrade_days` until `link_modes.ron` can change |
| Cargo warns about unused workspace dependencies (`rand`, `criterion`) | `criterion` waits for #14; `rand` is unnecessary, since `rand_chacha` brings the generator |
| `SLICE-ONLY` Floyd-Warshall replacement | Scheduled for Phase 2 Epic `#16` after vertical slice (`#14`, `#15`) |
| Full 2,500-node Earth map, 50 goods, full tech tree, Concert of Europe | Scheduled for Phase 2 Epics `#17`–`#19` |
