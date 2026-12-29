# STATE
Snapshot, not a log. Overwrite fields; history is in git.

focus: "#45 is being investigated: job types, terms of work, and targets wait for the operator's approval before any rule changes. #41 is merged (pull request #48). The map data of #17 has not started."
phase: Phase 2 — World Scale & Depth (operator approved the start; Phase 1 is merged and its macOS checks are done)
active_locks: "`crates/sim`, `crates/defs`, `data/`, `crates/app` (Claude, #45)"
next_issue: "#45 — Job Types and Terms of Work"
next_step: "#45, then #46 (Claude; rules and targets of each need the operator's approval first), then the map data of #17 (Gemini; locks `data/`, `crates/defs`, `crates/app`)"
awaiting_operator: the list and targets of #45; the order of #45, #46, and #47 in the roadmap; the time limits of ADR-054; whether snapshots should hold only the figures on screen (changes `crates/defs` and `crates/app`)

## Last Completed
- #41: people live on a job, a state office, the army, service, a plot, or property; owners rescue and build with their own money; people learn trades; unplayed countries set their taxes; `--play <country|nobody>` (ADR-055 to ADR-057). Save version 9. The approved targets hold for each country on 20 seeds with Britain idle; ADR-055 has the numbers.
- #17, first step: all figures of a full-size world come from one look at it (ADR-054). A snapshot takes 0.20–0.35 s in a Linux container instead of 227 s, the weekly history 0.20–0.30 s; on the operator's Mac 0.075 s and 0.069 s. The gate allows 1 s for each. Figures, hashes, and saves of the shipped map did not change.
- #16: markets call for their cheapest suppliers, found by one search per good that is repaired only where something changed (ADR-053). No limit on the links of a route. Save version still 8.
- Full size (2,500 nodes, 6,000 links, 50 goods; made up in `crates/sim/tests/common/world_scale.rs`), one core: a week takes 0.41 s on the operator's Mac (Apple M5 Pro), which keeps up with speed 3 but not 4, and 0.5–1.6 s in a Linux container. A quiet day takes about 1 ms in the container.
- Rivals widen their own fullest link even if a foreign one is fuller.
- 50-year / 20-seed idle balance: population `141%` avg (`138%`–`145%`), no treasury below zero, `4.7`/`46.7` private buildings without staff.
- 10-year CLI hash (seed 42): `5bb216b304a4cf2237706fc560feb6950b33557161c9a884b39a842c23548c94` (`data hash: 710169e18aa33acf599fb1163047bc4711ba709262a45e6e3cd0fcb41e2a2c5f`, `0.16 s` on Linux).

## macOS GUI Checks for #41 (done by the operator)
- `F6` livings, `F4` and `F8` after a year, `--play france`, and `--play nobody`: pass. The treasury of 12 Jan 1837 is the same as in a Linux container, to the pound.
- Not caught on screen: a project marked "by owners", because none was under way that day. A test covers the label, and the works of 1836 that owners built are in the list.

## macOS GUI Checks before #41 (done by the operator, 29 Dec 2026, Apple M5 Pro)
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
| Treasuries still end up with most of all the money | By 1914 they hold £2.5M of £3.3M, £1.6M of it an idle Britain's. Rivals keep about £0.4M each by lowering taxes, so a player who does nothing starves the economy | #46; idle player, 20 seeds |
| Carriers, builders, and tenants have no real jobs | Freight money goes to everyone nearby, projects build themselves, and plots have no landlord | #45 |
| An idle France or Prussia misses the targets of #41 | They are for an idle Britain. An idle France loses provinces with half of its people, and 21–40% of its workers have no living by 1914; an idle Prussia grows to 139% | ADR-055; 20 seeds each |
| Most prices rest near 63% of base, with spikes | Traders stock two weeks of demand (`stock_weeks`), but the price formula weighs that against one week, so a full market sits at 62.5%. Goods arrive in lumps, so a missed week makes a spike. Makers earn less for it | Sales-weighted price to 1914 is 0.78 of base since #41 (20 seeds), 0.64 before. With 1 week it was 0.82, with 3 weeks 0.59 |
| Before the first market day, almost everyone shows as without a living | A campaign opens with 95.7% in Britain, because nobody was hired yet; after a week it is 15% | Operator's screenshot of 1 Jan 1836; could show no value until then (`crates/app`) |
| A good that nobody makes or wants at a node shows its base price | Machinery at London reads £120.00 forever, as if it were traded | Screens could say "no trade" (`crates/app`) |
| Rivals act deterministically across seeds | France always issues first demand on `1 Sep 1840` across seeds 0–19 (ADR-043 #2) | 20-seed telemetry |
| No bonds, save/load, country picker, or seed picker UI | Seed 42 always, and another country only by `--play`; `F8` states bonds are absent. A start screen needs the operator's approval | `crates/app/src/app.rs`, `treasury.rs` |
| `ui::tests::movement` expects Liverpool shipyard to finish before London | Tuned `data/scenario.ron` sets Liverpool `2` / London `1`; test should explicitly pick the yard or wait for Liverpool | `crates/app/src/ui/tests/movement.rs:56` |

## Deferred
| item | reason |
|---|---|
| Move optional `economy.ron`, `governance.ron`, `military.ron`, `diplomacy.ron`, and `ai.ron` to required in `data/` | `economy.ron` and `ai.ron` now live in `data/`; removing built-in fallbacks requires `crates/defs` |
| Figures only for what is on screen; labels out of sight | Phase 2 `#17`; the first needs the operator's approval |
| Unused workspace dep `rand`; build time per link mode | `Cargo.toml` outside `#16` lock |
