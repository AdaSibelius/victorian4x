# STATE
Snapshot, not a log. Overwrite fields; history is in git.

focus: M8a (#12) built on `claude/m8a-diplomacy`: relations, treaties, plays, wars, fronts, blockades, conquest, and save version 7 in `crates/defs` and `crates/sim`. Proven headless; nothing of it is on screen yet.
phase: Phase 1 — Vertical Slice (M0 to M8a merged)
active_locks: none
next_issue: "#13 — [M8b] AI Country Loop & Diplomacy Console (F10)"
next_step: Merge PR 33 (`Move to…` fix), then start #13 on `claude/m8b-ai-diplomacy` (Recommended: Claude, high-reasoning; locks `crates/sim`, `crates/runner`, `crates/app`)
awaiting_operator: M5 (#7), M6b (#9), and M7b (#11) macOS GUI checks (M7b below); send back F12 p95 ms and any visual/UX notes

## Last Completed
- M8a (#12): ADR-038 to ADR-042; Gate #6 parts 1 and 3 in `crates/sim/tests/economy/diplomacy/gate.rs`. Ten-year hash `bae0ad9b67bc1d17563f170e5b457536efeeb074747f8c5d0c2555e725817c29` (Linux, seed 42).
- M8a merged as PR 32; M7b (#11): ADR-037, merged as PR 31.
- F9 `Move to…` could not be clicked while no yard had orders: the empty queue covered the fleet table. Found by the operator on macOS, fixed, and confirmed there.

## For #13
- Nobody answers for France and Prussia yet: the AI should sign pacts and peace when `explain_treaty_acceptance` or `explain_peace_acceptance` is 0 or more, and give its forces missions.
- F9 needs its Mission column and the `strength` of each formation (deferred by ADR-037 until missions exist).
- `Snapshot`, interrupts, and measures for treaties, wars, and fronts do not exist; `crates/sim` offers an `explain_*` for each number.

## M7b GUI Check (awaiting_operator)
Operator screenshots show the empty draft message, the Timber breakdown, and both queued orders. Still open: the other two messages of step 1, `Cancel`/reorder of step 3, and steps 4 and 5.
1. Run `cargo run --release -p app` and open `F9` (`Designs & Forces`): verify empty draft shows `"Add at least one component to the design."`, hull-only shows `"A ship class needs an engine or sail rig."`, and coal engine without bunker shows `"A coal-burning engine needs a coal bunker."`.
2. Assemble a sailing frigate (`Wooden Frigate Hull` + `Full Sail Rig` + `Seasoned Oak Bulwarks` + 8× `Long 32-Pounder`), click live `Disp (t)` and `Timber` cost to confirm Inspector shows component terms summing to `Total`, then click `Save Design` and step 1 day.
3. Queue the saved class at both `Shipyard, London` and `Shipyard, Liverpool`; verify both appear in `Shipyard & Arsenal Queues` with `Goods`, `Work`, and working `⏶`/`⏷`/`Cancel` controls.
4. Run at speed 4/5 until both fleets commission: verify `Fleets & Armies` shows `Fleet 1`/`Fleet 2` with live `Readiness` bars, `Arms`/`Grain` stores, `Range (km)`, and NO `Mission` column, and top-bar `Readiness` switches from `–` to a clickable percentage opening `NationalReadiness`.
5. Order a fleet to move to another British port via `Move to…`: confirm status changes to `→ Ordered to <Node>` and the Move control locks until arrival; verify `F12` p95 CPU/GPU stay `<= 8.3 ms`.

## Open problems
| problem | impact | evidence |
|---|---|---|
| Too little grain | Main cause of 5.7% 10-year population decline and London garrison grain shortage; tune farms/laborers in `data/` | Week 1: 347/wk made vs 972/wk wanted (36%) |
| Private buildings without cash never reopen | 7–9 of 43 buildings stall (ADR-018 #4); needs credit or bankruptcy decision | Coal falls 550/wk → ~70/wk |
| Owners save most dividends; owners count as unemployed | Cash drains over decades; Britain shows 76% unemployment | Balance for #15 |
| Prussia researches at a quarter of Britain's pace; most groups disapprove of every government | Follows from poor living standards; tune with grain supply | Prussia 0.8 points/wk vs 3.4; workingmen at -5 |
| No bonds; always starts campaign on seed 42 | `F8` shows debt/credit limit (ADR-025); no save/load/country picker yet | `crates/app/src/app.rs` |

## Deferred
| item | reason |
|---|---|
| Move built-in `economy.ron`, `governance.ron`, `military.ron`, and `diplomacy.ron` to `data/` and make required | Outside lock of #4/#5/#8/#9/#10/#12 (ADR-017, ADR-028, ADR-033, ADR-038) |
| Figures only for what is on screen; `SLICE-ONLY` Floyd-Warshall | Phase 2 `#16`/`#17` |
| Unused workspace deps (`rand`, `criterion`); build time per link mode | `criterion` waits for #14; `link_modes.ron` unchanged |
