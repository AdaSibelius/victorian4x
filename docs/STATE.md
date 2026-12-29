# STATE
Snapshot, not a log. Overwrite fields; history is in git.

focus: M9a (#14) is done on `claude/m9a-benchmarks-qa`, with an open PR: `criterion` benchmarks, `--stress`, and 50 years for 20 seeds (ADR-049, ADR-050).
phase: Phase 1 — Vertical Slice (M0 to M8b merged, M9a in review)
active_locks: `crates/sim`, `crates/cli`, `crates/app` until the PR of #14 is merged
next_issue: "#15 — [M9b] Balance Tuning, UX Audit & README"
next_step: Merge the PR of #14, then start #15 (Recommended: Gemini, balanced; locks `data/`, `README.md`, `docs/`)
awaiting_operator: M5 (#7), M6b (#9), M7b (#11), and M9a (#14) macOS checks (the last two below)

## Last Completed
- M9a (#14): the full gate also runs `stability` (68 s here) and `bench`. Save version still 8; same ten-year hash as after M8b, `1b7056b938bd67ce649f3b4ccc60804e915985ee6cdceeb901ab81262fe30359` (Linux, seed 42).
- Measured on Linux: ten years 0.19 s; a daily tick 13 µs, weekly 253 µs, monthly 201 µs; a year 22 ms.
- M8b (#13): ADR-043 to ADR-048, confirmed by the operator on macOS. Its critic loop halted on paperwork; colonies of rivals (ADR-047) and everything after them were not reviewed.

## M9a Check (awaiting_operator)
Built, and seen running on Linux without a real GPU, where frame times say nothing about the target.
1. Run `cargo run --release -p app -- --stress`. Markets opens for the world, with frame times on the map. Scroll to the end (`Cape Outpost 12`): CPU and GPU p95 stay `<= 8.3 ms`.
2. Press `5`, open `F4` and then `F6`, scroll, and click a number: the Inspector explains it, both p95 stay within the target, and the game does not pause.
3. Run `cargo run --release -p cli -- --years 10 --seed 42`: `simulated` is below 2 s, and the state hash is the one above. A different hash means that macOS and Linux diverge.
4. Send back a screenshot of steps 1 and 2 and the output of step 3.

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
| Fifty years without a player end in debt and decline | 70% to 86% of the people are left, and 37 of 60 treasuries are at the credit limit; balance for #15 | Seeds 0 to 19, `stability` (ADR-049) |
| No bonds; always starts campaign on seed 42 | `F8` shows debt/credit limit (ADR-025); no save/load/country picker yet | `crates/app/src/app.rs` |

## Deferred
| item | reason |
|---|---|
| Move built-in `economy.ron`, `governance.ron`, `military.ron`, `diplomacy.ron`, and `ai.ron` to `data/` and make required | Outside lock of #4/#5/#8/#9/#10/#12/#13 (ADR-017, ADR-028, ADR-033, ADR-038, ADR-043) |
| Figures only for what is on screen (18 ms a snapshot with 144 nodes); labels of nodes out of sight; `SLICE-ONLY` Floyd-Warshall | Phase 2 `#16`/`#17` |
| Unused workspace dep `rand`; build time per link mode | `link_modes.ron` unchanged |
