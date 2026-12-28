# STATE
Snapshot, not a log. Overwrite fields; history is in git.

focus: M6b (#9) built on `agy/m6b-politics`: politics/research/bureaucracy `Measure`s projected, F7 Politics & Laws and F11 Research & Event Log docked screens, live top-bar Bureaucracy/Research/Unrest. `crates/sim` and save version 5 untouched.
phase: Phase 1 — Vertical Slice (M0 to M6a merged; M6b PR open)
active_locks: none
next_issue: "#10 — [M7a] Ship/Military Component Math, Shipyard Queues & Fleet/Army Supply (sim)"
next_step: Merge the M6b PR, then start #10 on `claude/m7a-forces` (Recommended: Claude, high-reasoning; locks `crates/defs` and `crates/sim`)
awaiting_operator: M5 (#7) and M6b (#9) macOS GUI checks below; send back F12 p95 ms and any visual/audio notes

## Last Completed
- M6b (#9): Added government `Measure`s (`Clout`, `Approval`, `GroupRealWage`, `GroupLiving`, `Unrest`, `RealWage`, `AverageTariff`, `ResearchPoints`, `BranchPoints`, `TechProgress`, `Bureaucracy`) and `Snapshot` `laws`/`research` projections; built F7, F11 (3-branch tree + embedded Event Log), and live top-bar indicators.
- M6a (#8): ADR-028 to ADR-032, merged as PR 28. Ten-year hash `195db4efe54e865280b4bdb249c95160d37eba513c58197ec96519ee9d9a99a7` (Linux, seed 42).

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
| No bonds; always starts campaign on seed 42 | `F8` shows debt/credit limit (ADR-025); no save/load/country picker yet | `crates/app/src/app.rs` |

## Deferred
| item | reason |
|---|---|
| Move built-in `economy.ron` and `governance.ron` to `data/` and make required | Outside lock of #4/#5/#8/#9 (ADR-017, ADR-028) |
| Top-bar Readiness | Belongs to #11 (M7b) |
| Figures only for what is on screen; `SLICE-ONLY` Floyd-Warshall | Phase 2 `#16`/`#17` |
| Unused workspace deps (`rand`, `criterion`); build time per link mode | `criterion` waits for #14; `link_modes.ron` unchanged |
