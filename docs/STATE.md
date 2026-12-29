# STATE
Snapshot, not a log. Overwrite fields; history is in git.

focus: #41 is measured, no rule is changed yet. It waits for the operator to approve rules and targets. The map data of #17 has not started.
phase: Phase 2 — World Scale & Depth (operator approved the start; Phase 1 is merged and its macOS checks are done)
active_locks: none
next_issue: "#41 — Jobs and Hunger: Stop the Slow Decline of the Economy"
next_step: "#41 (Claude; locks `crates/sim`, `crates/defs`, `data/`, and `crates/app` if approved), then #45 and #46 (Claude), then the map data of #17 (Gemini; locks `data/`, `crates/defs`, `crates/app`)"
awaiting_operator: rules and targets for #41, and `crates/app` as a lock for it; the order of #45, #46, and #47 in the roadmap; the time limits of ADR-054; whether snapshots should hold only the figures on screen (changes `crates/defs` and `crates/app`)

## Last Completed
- #17, first step: all figures of a full-size world come from one look at it (ADR-054). A snapshot takes 0.20–0.35 s in a Linux container instead of 227 s, the weekly history 0.20–0.30 s; on the operator's Mac 0.075 s and 0.069 s. The gate allows 1 s for each. Figures, hashes, and saves of the shipped map did not change.
- #16: markets call for their cheapest suppliers, found by one search per good that is repaired only where something changed (ADR-053). No limit on the links of a route. Save version still 8.
- Full size (2,500 nodes, 6,000 links, 50 goods; made up in `crates/sim/tests/common/world_scale.rs`), one core: a week takes 0.41 s on the operator's Mac (Apple M5 Pro), which keeps up with speed 3 but not 4, and 0.5–1.6 s in a Linux container. A quiet day takes about 1 ms in the container.
- Rivals widen their own fullest link even if a foreign one is fuller.
- 50-year / 20-seed idle balance: population `96.4%` avg (`95.6%`–`98.0%`), no treasury below zero, `9.9`/`61.8` buildings stalled.
- 10-year CLI hash (seed 42): `664633fd3dc05711fb38e48d004859c4d33425e70c661b3727166a816c6d2ce6` (`data hash: 9d57361083aaf4542f0c7e2858641f74ceb8b622a5a78df8cdf2e8e7d1c5842f`, `0.15 s` on Linux).

## macOS GUI Checks (done by the operator, 29 Dec 2026, Apple M5 Pro)
- `F9` designer and both shipyards: pass. All map lenses: pass; `F12` p95 CPU `0.52 ms`, GPU `4.03 ms`.
- Ten years at speed 5: prices at London looked odd (grain swings, coal spikes and then stays flat, machinery never moves). The two rows on prices below explain them.

## Open problems
| problem | impact | evidence |
|---|---|---|
| A full-size week takes 0.41 s on an M5 Pro | Speeds 4 and 5 run slower than labeled once #17 ships the full map | ADR-053; `cargo bench -p sim --bench tick -- full_size` |
| History of a full-size world fills the memory | Ten years hold 522 values of 1.18 million figures: 4.9 GB, at 9.4 MB a week. Has to be solved before the full map is played for long | Calculated from `crates/defs/src/history.rs` (8 bytes a value); outside the locks of the first step |
| A full-size snapshot still holds 1.18 million figures | Speed 3 cannot keep to 0.7 s a week with seven of them: on the Mac a week takes about 1.0 s. A frame that lets go of the last copy of one has to clear it away, about 50 ms in a container | ADR-054; needs figures on demand, which changes the snapshot contract |
| Transit pacts double the time of a full-size market day | 150 of them (600 pacts in all) take it from 1.4 to 2.5 s in a container, above the 2.3 s of ADR-053, whose test has no pacts | Both worlds side by side, weeks 5 and 6; goods that may go on keep a place for each origin |
| A slow market day is not made up for | The pacer drops the delay, so the six quiet days after it still take their full time | `Pacer::ticked` in `crates/runner/src/pacing.rs` |
| 65–80% of workers have no job, so they cannot pay for food | With nobody playing, Britain shrinks to 72% of its people by 1914 and owes £481k; averages over the countries hide it | #41; 10 seeds, 1836–1914 |
| Treasuries end up with most of all the money | Money is never created (ADR-018) and rivals never change their tax, so nobody else can buy or hire. By 1914 the three treasuries hold about £2.8M of £3.1M | #41, #46; idle player, 20 seeds. A rough trial in which rivals set their tax by need took France from 142% to 200% of its people and Prussia from 95% to 126%, with no other rule changed (4 seeds) |
| Clerks, officers, soldiers, and carriers have no real jobs | Clerks run the bureaucracy unpaid, armies have no people or pay, and freight money goes to everyone nearby | #41, #45; Britain starts with about 3,400 clerk workers and 300 clerk jobs |
| Most prices rest near 63% of base, with spikes | Traders stock two weeks of demand (`stock_weeks`), but the price formula weighs that against one week, so a full market sits at 62.5%. Goods arrive in lumps, so a missed week makes a spike. Makers earn less for it | #41. Sales-weighted price over 8 seeds to 1914: 0.82 of base with 1 week, 0.64 with 2, 0.59 with 3; jobs barely change (33%, 30%, 29%) |
| A good that nobody makes or wants at a node shows its base price | Machinery at London reads £120.00 forever, as if it were traded | Screens could say "no trade" (`crates/app`) |
| Private buildings without cash never reopen | A handful of buildings stall permanently when cash hits 0 (ADR-018 #4); needs credit/bankruptcy mechanic | ~9.9/61.8 avg at 50y |
| Owners count as unemployed | `capitalists`/`landowners` inflate reported unemployment rates | ADR-018/ADR-020 (`crates/sim`) |
| Rivals act deterministically across seeds | France always issues first demand on `1 Sep 1840` across seeds 0–19 (ADR-043 #2) | 20-seed telemetry |
| No bonds, save/load, country picker, or seed picker UI | Campaign always starts as Britain on seed 42; `F8` states bonds are absent | `crates/app/src/app.rs`, `treasury.rs` |
| `ui::tests::movement` expects Liverpool shipyard to finish before London | Tuned `data/scenario.ron` sets Liverpool `2` / London `1`; test should explicitly pick the yard or wait for Liverpool | `crates/app/src/ui/tests/movement.rs:56` |

## Deferred
| item | reason |
|---|---|
| Move optional `economy.ron`, `governance.ron`, `military.ron`, `diplomacy.ron`, and `ai.ron` to required in `data/` | `economy.ron` and `ai.ron` now live in `data/`; removing built-in fallbacks requires `crates/defs` |
| Figures only for what is on screen; labels out of sight | Phase 2 `#17`; the first needs the operator's approval |
| Unused workspace dep `rand`; build time per link mode | `Cargo.toml` outside `#16` lock |
