# STATE
Snapshot, not a log. Overwrite fields; history is in git.

focus: M7b (#11) built on `agy/m7b-designer`: F9 Designs & Forces split-pane UI, military Snapshot projection, live top-bar Readiness, and 1836–1860 component/cloth/arms balance. Built, not yet seen running on macOS.
phase: Phase 1 — Vertical Slice (M0 to M7a merged; M7b PR open)
active_locks: none
next_issue: "#12 — [M8a] Diplomacy, Treaties, Supply-Driven Warfare, Blockades & Conquest (sim)"
next_step: Merge the M7b PR, then start #12 on `claude/m8a-diplomacy` (Recommended: Claude, high-reasoning; locks `crates/defs`, `crates/sim`)
awaiting_operator: M5 (#7), M6b (#9), and M7b (#11) macOS GUI checks (M7b below); send back F12 p95 ms and any visual/UX notes

## Last Completed
- M7b (#11): ADR-037. Ten-year hash `cda8ce87951ca760d3cd799df3edf8eaec8d5567220c16a3d4596d31d25fa84d` (Linux, seed 42).
- M7a (#10): ADR-033 to ADR-036, merged as PR 30.

## M7b GUI Check (awaiting_operator)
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
| Move built-in `economy.ron`, `governance.ron`, and `military.ron` to `data/` and make required | Outside lock of #4/#5/#8/#9/#10 (ADR-017, ADR-028, ADR-033) |
| Mission column in F9 Fleets & Armies | Simulation has no missions yet; deferred to M8 (#12/#13) per operator decision (ADR-037) |
| Figures only for what is on screen; `SLICE-ONLY` Floyd-Warshall | Phase 2 `#16`/`#17` |
| Unused workspace deps (`rand`, `criterion`); build time per link mode | `criterion` waits for #14; `link_modes.ron` unchanged |
