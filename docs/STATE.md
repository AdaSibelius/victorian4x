# STATE
Snapshot, not a log. Overwrite fields; history is in git.

focus: M8b (#13) built on `claude/m8b-ai-diplomacy`: rivals that act, F10, the live Military lens, diplomatic alerts, and F9 missions. Proven headless; not yet seen running on macOS.
phase: Phase 1 — Vertical Slice (M0 to M8a merged, M8b in review)
active_locks: none
next_issue: "#14 — [M9a] Criterion Benchmarks, 500-Row Stress Harness & 50-Year/20-Seed QA"
next_step: Merge the pull request of #13, then start #14 (Recommended: Claude, high-reasoning; locks `crates/sim`, `crates/cli`, `crates/app`)
awaiting_operator: M5 (#7), M6b (#9), M7b (#11), and M8b (#13) macOS GUI checks (the last two below); send back F12 p95 ms and any visual/UX notes

## Last Completed
- M8b (#13): ADR-043 to ADR-047. Ten-year hash with rivals `fb732c5d8792842824663e40a85b2d8a964c3c0b7af59bc67d68d2a87b9959bf` (Linux, seed 42).
- Critic loop (deep) for #13: all criteria pass after three rounds, but the verifier rejected the paperwork (an artifact verdict carried over from round 2), so it counts as halted; the operator decides whether to land. Colonies of rivals (ADR-047) came after it and were not reviewed.
- M8a (#12): ADR-038 to ADR-042; Gate #6 parts 1 and 3 in `crates/sim/tests/economy/diplomacy/gate.rs`.

## M8b GUI Check (awaiting_operator)
1. Run `cargo run --release -p app`, open `F10`, and run at speed 4: by summer 1836 a rival offers a pact, the clock stops, and top-bar `Diplomatic` counts it. Click its `Worth to us` number: the terms add up to the total. `Sign` it.
2. Pick the other power, tick `Reparations`, and click the `Would give in` number: the Inspector lists the cost of the demand. `Make demands` shows `Ordered` until the next day.
3. Refuse all pacts, raise no forces, and claim nothing. On 1 January 1838 the clock stops, and the log says that France founds a colony at the West African Coast; `F10` shows its progress. By 1841 a rival makes demands, `Ultimatum` leads the alerts, and `Give in` or `Declare war` ends the wait.
4. In the war, pick the lens `Military Supply / Fronts`: fronts are red with a badge that moves, taken nodes read `Held by …`, and closed sea lanes are orange. `Sign peace` on `F10` ends it.
5. Commission a fleet and give it a `Mission` on `F9`: its status changes to `On a mission`, and the lane shows `Patrol`. `F12` p95 CPU/GPU stay `<= 8.3 ms`.

## M7b GUI Check (awaiting_operator)
Operator screenshots show the empty draft message, the Timber breakdown, and both queued orders. Still open: the other two messages of step 1, `Cancel`/reorder of step 3, and steps 4 and 5.
1. Run `cargo run --release -p app` and open `F9` (`Designs & Forces`): verify empty draft shows `"Add at least one component to the design."`, hull-only shows `"A ship class needs an engine or sail rig."`, and coal engine without bunker shows `"A coal-burning engine needs a coal bunker."`.
2. Assemble a sailing frigate (`Wooden Frigate Hull` + `Full Sail Rig` + `Seasoned Oak Bulwarks` + 8× `Long 32-Pounder`), click live `Disp (t)` and `Timber` cost to confirm Inspector shows component terms summing to `Total`, then click `Save Design` and step 1 day.
3. Queue the saved class at both `Shipyard, London` and `Shipyard, Liverpool`; verify both appear in `Shipyard & Arsenal Queues` with `Goods`, `Work`, and working `⏶`/`⏷`/`Cancel` controls.
4. Run at speed 4/5 until both fleets commission: verify `Fleets & Armies` shows `Fleet 1`/`Fleet 2` with live `Readiness` bars, `Arms`/`Grain` stores, and `Range (km)`, and top-bar `Readiness` switches from `–` to a clickable percentage opening `NationalReadiness`.
5. Order a fleet to move to another British port via `Move to…`: confirm status changes to `→ Ordered to <Node>` and the Move control locks until arrival; verify `F12` p95 CPU/GPU stay `<= 8.3 ms`.

## Open problems
| problem | impact | evidence |
|---|---|---|
| Too little grain | Main cause of 5.7% 10-year population decline and London garrison grain shortage; tune farms/laborers in `data/` | Week 1: 347/wk made vs 972/wk wanted (36%) |
| Private buildings without cash never reopen | 7–9 of 43 buildings stall (ADR-018 #4); needs credit or bankruptcy decision | Coal falls 550/wk → ~70/wk |
| Owners save most dividends; owners count as unemployed | Cash drains over decades; Britain shows 76% unemployment | Balance for #15 |
| Prussia researches at a quarter of Britain's pace; most groups disapprove of every government | Follows from poor living standards; tune with grain supply | Prussia 0.8 points/wk vs 3.4; workingmen at -5 |
| Rivals act nearly alike for every seed, and signing every pact keeps the peace for ten years | Little variety between campaigns; tune `ai.ron` in #15 | 20 seeds: France's demands always come on 1 Sep 1840 |
| No bonds; always starts campaign on seed 42 | `F8` shows debt/credit limit (ADR-025); no save/load/country picker yet | `crates/app/src/app.rs` |

## Deferred
| item | reason |
|---|---|
| Move built-in `economy.ron`, `governance.ron`, `military.ron`, `diplomacy.ron`, and `ai.ron` to `data/` and make required | Outside lock of #4/#5/#8/#9/#10/#12/#13 (ADR-017, ADR-028, ADR-033, ADR-038, ADR-043) |
| Figures only for what is on screen; `SLICE-ONLY` Floyd-Warshall | Phase 2 `#16`/`#17` |
| Unused workspace deps (`rand`, `criterion`); build time per link mode | `criterion` waits for #14; `link_modes.ron` unchanged |
