# STATE
Snapshot, not a log. Overwrite fields; history is in git.

focus: M7a (#10) built on `claude/m7a-forces`: ship and army designs, yard queues, supply, readiness, movement, save version 6. Nothing of it is on screen yet.
phase: Phase 1 — Vertical Slice (M0 to M6b merged; M7a PR open)
active_locks: none
next_issue: "#11 — [M7b] Ship/Military Designer UI (F9) & Balance"
next_step: Merge the M7a PR, then start #11 on `agy/m7b-designer` (Recommended: Gemini, high-reasoning visual; locks `crates/runner`, `crates/app`, `data/`, and `Measure` in `crates/defs`)
awaiting_operator: M5 (#7) and M6b (#9) macOS GUI checks (M6b below); send back F12 p95 ms and any visual/audio notes

## Last Completed
- M7a (#10): ADR-033 to ADR-036. Ten-year hash `8a0abea16e02b0afee028b5c9405851e8e5ca2f79615a6620aea06862f6fda13` (Linux, seed 42).
- M6b (#9): F7, F11, and live top-bar indicators, merged as PR 29.

## Notes for #11
- Commands: `SaveDesign`, `OrderUnits`, `MoveFormation`; `CancelProject` and `MoveProject` also take unit orders.
- Numbers: `sim::explain_design` for unsaved parts; `World::explain_yard_work`, `explain_progress`, `explain_materials`, `explain_readiness`, `explain_upkeep`, `explain_stores`, `explain_range`.
- `Measure` has no military entries and the snapshot no designs, yards, or formations. `crates/app` matches `Measure` exhaustively, so both change together.

## M6b GUI Check (awaiting_operator)
1. Run `cargo run --release -p app`: verify top-bar `Bureaucracy`, `Research`, and `Unrest` show live numbers (only `Readiness` stays `–`) and clicking each opens its Inspector derivation.
2. Open `F7` (Politics & Laws): verify Interest Groups table shows Clout, Approval, Real Wage, Living Std; click an Approval value and drill through `Standard of living`, `What wages buy`, `Income tax`, and any law/tariff term.
3. In `F7`, preview stance effects under `Trade Policy`, `Taxation`, and `Colonial Policy`; click `Enact` on `Free Trade`, confirm `→ Pending` appears, and step 1 day to confirm it becomes `In force` and updates Inspector approval terms.
4. Open `F11` (Research & Event Log): verify all 3 branch columns (`Industry`, `Society`, `Military / Naval`) fit without clipping; click `Industry Focus` share preset and `Research` on an available tech, confirming progress bar, weekly points, and ETA update.
5. In `F11`'s embedded Event Log (and bottom strip), filter by category and search text, then run past `1 Jan 1837` with `F12` open confirming p95 CPU/GPU stay `<= 8.3 ms`.

## Open problems
| problem | impact | evidence |
|---|---|---|
| Too little grain | Main cause of 5.7% 10-year population decline; tune farms/laborers in `data/` | Week 1: 347/wk made vs 972/wk wanted (36%) |
| Raw cotton covers ~1/5 of mill capacity | Manchester/Lille mills mostly idle; tune West Africa plantation & laborers in `data/` | Supply 35/wk vs 215/wk capacity |
| Private buildings without cash never reopen | 7–9 of 43 buildings stall (ADR-018 #4); needs credit or bankruptcy decision | Coal falls 550/wk → ~70/wk |
| Owners save most dividends; owners count as unemployed | Cash drains over decades; Britain shows 76% unemployment | Balance for #15 |
| Prussia researches at a quarter of Britain's pace; most groups disapprove of every government | Follows from poor living standards; tune with grain supply | Prussia 0.8 points/wk vs 3.4; workingmen at -5 |
| Shipyards wait for sailcloth; arms run short | With an army at each arsenal and a fleet at each port, London's frigate is not begun in 5 years, and fleets at Le Havre and Hamburg fall to 0 readiness by year 5. Fleets alone stay at 1.00 | London's tailors buy all cloth first (ADR-006); all arms factories together make ~11/wk by then |
| No bonds; always starts campaign on seed 42 | `F8` shows debt/credit limit (ADR-025); no save/load/country picker yet | `crates/app/src/app.rs` |

## Deferred
| item | reason |
|---|---|
| Move built-in `economy.ron`, `governance.ron`, and `military.ron` to `data/` and make required | Outside lock of #4/#5/#8/#9/#10 (ADR-017, ADR-028, ADR-033) |
| Top-bar Readiness | Belongs to #11 (M7b) |
| Figures only for what is on screen; `SLICE-ONLY` Floyd-Warshall | Phase 2 `#16`/`#17` |
| Unused workspace deps (`rand`, `criterion`); build time per link mode | `criterion` waits for #14; `link_modes.ron` unchanged |
