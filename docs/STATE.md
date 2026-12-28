# STATE
Snapshot, not a log. Overwrite fields; history is in git.

focus: M5 (#7) built on agy/m5-map: persistent schematic map, 6 lenses, cross-highlight, ⌘K palette, ⌘[/⌘] history, live top bar, Event Log filter, mutable audio cues (built, not yet seen running on macOS)
phase: Phase 1 — Vertical Slice (M0 to M4 merged; M5 PR open)
active_locks: none
next_issue: "#8 — [M6a] Politics, Research & Colonization (sim)"
next_step: Run M5 macOS GUI check and merge PR, then start #8 on branch claude/m6a-politics (Recommended: Claude, high-reasoning; locks crates/defs, crates/sim)
awaiting_operator: M5 (#7) macOS GUI verification (5 steps below); send back F12 p95 ms and any visual/audio notes

## Last Completed
- M5 (#7, pending macOS check): ADR-027. Built schematic network map with pan/zoom/fit, parallel curved links, ownership halos, all 6 lenses + legends, bidirectional map/table/Inspector cross-highlighting, ⌘K palette, ⌘[/⌘] history, live top-bar `Treasury`/`Prices`/`Living Std`/`Freight`/`Alerts`, filterable Event Log, and mutable macOS `afplay` cues (`D7`). Pure derived measures only; saves stay v4.
- M4 (#6): ADR-024 to ADR-026. Verified on macOS (10-year hash `c7994a62d5183ab46016d1568119a1ade167a1befe68ae3b9c935deba113a20d`).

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
| No bonds; always starts campaign on seed 42 | `F8` shows debt/credit limit (ADR-025); no save/load/country picker yet | `crates/app/src/app.rs` |

## Deferred
| item | reason |
|---|---|
| Move built-in `economy.ron` to `data/` and make required | Outside lock of #4/#5 (ADR-017) |
| Top-bar Bureaucracy, Research, Unrest, and Readiness | Belong to #9 (M6b) and #11 (M7b) |
| Figures only for what is on screen; `SLICE-ONLY` Floyd-Warshall | Phase 2 `#16`/`#17` |
| Unused workspace deps (`rand`, `criterion`); build time per link mode | `criterion` waits for #14; `link_modes.ron` unchanged |
