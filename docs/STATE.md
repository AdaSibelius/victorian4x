# STATE
Snapshot, not a log. Overwrite fields; history is in git.

focus: M6a (#8) built on claude/m6a-politics: laws, interest groups, three-branch research, bureaucracy, and frontier colonies in `crates/sim`; save version 5. Nothing of it is on screen yet
phase: Phase 1 — Vertical Slice (M0 to M5 merged; M6a PR open)
active_locks: none
next_issue: "#9 — [M6b] Politics & Laws (F7) and Research & Event Log (F11) Console Screens"
next_step: Merge the M6a PR, then start #9 on agy/m6b-politics (Recommended: Gemini, balanced; locks crates/runner, crates/app, and crates/defs for new `Measure`s only)
awaiting_operator: M5 (#7) macOS GUI verification (5 steps below), if not done yet; send back F12 p95 ms and any visual/audio notes

## Last Completed
- M6a (#8): ADR-028 to ADR-032. Gates #4, #5 part 1, and #6 part 2 have tests in `crates/sim/tests/economy/government/`. Ten-year hash `195db4efe54e865280b4bdb249c95160d37eba513c58197ec96519ee9d9a99a7` (Linux, seed 42).
- M5 (#7): ADR-027, merged as PR 27.

## Notes for #9
- `Measure` lives in `crates/defs` and has no entries for clout, approval, unrest, real wage, research, bureaucracy, or colonies. The `explain_*` functions to project are in `crates/sim/src/explain/government.rs`.
- New `Cause`s already have display names in `crates/app/src/facts/causes.rs` (operator approved that file for #8).
- `EnactLaw`, `SetResearch`, and `SetResearchShares` are ready to dispatch; refusals read as sentences.

## M5 GUI Check (awaiting_operator)
1. Run `cargo run --release -p app`: verify dark Retina console, schematic map shows Britain/France/Prussia + 2 Frontiers with curved parallel links, pan/zoom/Fit work, and `F2` collapses/restores docked ledgers.
2. Cycle all 6 lenses (including `Price of Good` picker and `Military Supply / Fronts` empty-front banner); click nodes/links in `Price`, `Shortage`, `Freight Load`, and `Standard of Living` and confirm the Inspector opens their exact derivations and sparklines.
3. Open `F3`/`F5` beside or below the map: click London on the map to see London rows highlight in tables, and click a link/market row to see it highlight gold on the map.
4. Press `⌘K` (type `"Manchester"`, hit `Enter`), `⌘[` / `⌘]` (step selection back/forward), `Space`/`1`–`5`/`Esc`, and filter the bottom Event Log by category and search text without focus traps.
5. Run at speed 5 past `1 Jan 1837` with `F12` open: confirm soft New Year chime plays when unmuted, stops when `🔊 Audio` is toggled to `🔇 Muted`, and p95 CPU/GPU stay `<= 8.3 ms`.

## Open problems
| problem | impact | evidence |
|---|---|---|
| Too little grain | Main cause of 5.7% 10-year population decline; tune farms/laborers in `data/` | Week 1: 347/wk made vs 972/wk wanted (36%) |
| Raw cotton covers ~1/5 of mill capacity | Manchester/Lille mills mostly idle; tune West Africa plantation & laborers in `data/` | Supply 35/wk vs 215/wk capacity |
| Private buildings without cash never reopen | 7–9 of 43 buildings stall (ADR-018 #4); needs credit or bankruptcy decision | Coal falls 550/wk → ~70/wk |
| Owners save most dividends; owners count as unemployed | Cash drains over decades; Britain shows 76% unemployment | Balance for #8 and #15 |
| Prussia researches at a quarter of Britain's pace; most groups disapprove of every government | Follows from poor living standards; tune with grain supply | Prussia 0.8 points/wk vs 3.4; workingmen at -5 |
| No bonds; always starts campaign on seed 42 | `F8` shows debt/credit limit (ADR-025); no save/load/country picker yet | `crates/app/src/app.rs` |

## Deferred
| item | reason |
|---|---|
| Move built-in `economy.ron` and `governance.ron` to `data/` and make required | Outside lock of #4/#5/#8 (ADR-017, ADR-028) |
| Top-bar Bureaucracy, Research, Unrest, and Readiness | Belong to #9 (M6b) and #11 (M7b) |
| Figures only for what is on screen; `SLICE-ONLY` Floyd-Warshall | Phase 2 `#16`/`#17` |
| Unused workspace deps (`rand`, `criterion`); build time per link mode | `criterion` waits for #14; `link_modes.ron` unchanged |
