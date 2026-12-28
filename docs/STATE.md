# STATE
Snapshot, not a log. Overwrite fields; history is in git.

focus: M4 (#6) built: ledgers F1, F3 to F6, and F8, the Inspector, and the Watch List, on the real scenario; PR open
phase: Phase 1 — Vertical Slice (M0 to M3 merged; M4 PR open)
active_locks: crates/defs, crates/sim, crates/runner, crates/app (M4 PR open)
next_issue: "#7 — [M5]"
next_step: Merge the M4 PR, then start #7 on branch agy/m5-map (Recommended: Gemini, high-reasoning UI tier). #7 locks only `crates/app`, so #8 (`crates/defs`, `crates/sim`; Claude) can run beside it
awaiting_operator: on macOS, from the project folder
1. `cargo run -p cli -- --years 10 --seed 42` prints state hash `c7994a62d5183ab46016d1568119a1ade167a1befe68ae3b9c935deba113a20d` (from Linux; equal hashes prove ADR-004 across platforms).
2. `cargo run --release -p app`, press `F3`, then `4` and wait ten seconds, then `Space`: prices moved. Click any price: the Inspector lists terms, a total equal to the price, and a chart. `⌥`-click does the same.
3. Press `F4`, click `Expand` twice, then `+1 day`: the queue lists both. `⏷`, `Cancel`, and another method work, and nothing jumps under the pointer.
4. Press `F8`, drag the income tax field, then `+1 day`: the rate is the new one. Press `F5` and upgrade a link: it appears in the queue of `F4`.
5. Press `F3`, choose `World`, press `5` and `F12`: CPU and GPU stay within 8.3 ms. Send a screenshot.

## Last Completed
- M4 (#6): ADR-024 to ADR-026. Seen running on Linux with software rendering; drawing the interface takes at most 1 ms a frame there. Saves are version 4.

## The scenario with freight
Ten years, 20 seeds: population falls 5.7% (5.5% to 5.9%; 13% before freight) and the standard of living averages 4.1 of 20 (3.7 to 4.5; near 1 before). About 219,000 tons are shipped and £111,000 of tariffs paid. Most links stay far below 90% load, so congestion shows only in tests with smaller capacities.

## Open problems
| problem | impact | evidence |
|---|---|---|
| Too little grain | Main cause of the population decline. Tune farms and laborers in `data/` | Week 1: 347/wk made, 972/wk wanted (36%). Farms are 60% to 90% staffed |
| Raw cotton covers about a fifth of what the mills can use | Mills at Manchester and Lille mostly idle. All cotton is shipped, so growing it is the limit: West Africa's laborers fill about half its jobs. Tune in `data/`: plantation level 6 (231/wk) and about 40,000 laborers there | Mills use 153 + 62 = 215/wk; supply is 35/wk in week 1, 39 after two years, 45 after ten |
| A private building without cash never reopens | 7 to 9 of 43 buildings end that way. Coal falls from 550/wk to about 70: idle mills want little, the glut ruins mines, and they stay shut. The rule dates from #4 | ADR-018 point 4; needs credit or bankruptcy, so an operator decision |
| Owners save most dividends, since nothing takes investment | Money drains from workers and treasuries over decades; states reach the credit limit in 9 to 10 years in the one-node test | Balance for #8 (taxes) and #15 |
| Unemployment looks like a bug: 76% in Britain, near 100% among capitalists and landowners | `F1` and `F6` now show it. Owners count as looking for work although they live on dividends | Balance for #15; leaving owners out of the workforce is a rule change in `crates/sim` |
| There are no bonds | `F8` in the brief lists a bond register; it shows debt and the credit limit instead | ADR-025; needs an issue with rules for interest and default |
| The app always starts a new campaign with seed 42 | No way to save, load, or choose a country yet | `crates/app/src/app.rs` |

## Deferred
| item | reason |
|---|---|
| Move the built-in `economy.ron` to `data/` and make it required | `data/` was outside the locks of #4 and #5 (ADR-017) |
| Live indicators in the top bar | Belong to #7 and #9; the numbers exist as measures |
| Figures only for what is on screen | Needed for the full map (#17), not for 1,500 figures (ADR-024) |
| Build time per link mode | A flat `link_upgrade_days` until `link_modes.ron` can change |
| Cargo warns about unused workspace dependencies (`rand`, `criterion`) | `criterion` waits for #14; `rand` is unnecessary, since `rand_chacha` brings the generator |
| `SLICE-ONLY` Floyd-Warshall replacement | Scheduled for Phase 2 Epic `#16` after vertical slice (`#14`, `#15`) |
| Full 2,500-node Earth map, 50 goods, full tech tree, Concert of Europe | Scheduled for Phase 2 Epics `#17`–`#19` |
