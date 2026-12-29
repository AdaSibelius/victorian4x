# STATE
Snapshot, not a log. Overwrite fields; history is in git.

focus: "#46 is built: taxes, relief, schools, bonds, bankruptcy, banks, and price levels. One target of ADR-064 is open. The map data of #17 has not started."
phase: Phase 2 — World Scale & Depth (operator approved the start; Phase 1 is merged and its macOS checks are done)
active_locks: `crates/sim`, `crates/defs`, `data/`, `crates/app` (Claude, #46)
next_issue: "#17 — Full 1836–1914 Earth Map (map data)"
next_step: "The operator decides how an idle France keeps to its debt (ADR-064); then the review and pull request of #46; then the map data of #17 (Gemini; locks `data/`, `crates/defs`, `crates/app`). A balance pass follows #19 at the operator's request (ROADMAP)"
awaiting_operator: F8 on macOS (built, not yet seen running there): (1) `cargo run -p app`, F8: the page scrolls through rates, the ledger, bonds, and tariffs; (2) set the land tax by hand: the box "The Treasury sets the rates" clears; (3) Borrow £10,000, a day later: lenders appear, and the treasury grows; (4) Repay: the debt shrinks; (5) click any number: its terms add up. Also the time limits of ADR-054; whether snapshots should hold only the figures on screen (changes `crates/defs` and `crates/app`)

## Last Completed
- #46: land tax, two excises, port dues, poor relief, and schools; bonds with lenders at home and abroad, and bankruptcy; treasuries that set their own rates; banks that create notes, and price levels (ADR-061 to ADR-065). Save version 11.
- #45: who carries, builds, rents a plot, or emigrates; land and labor laws, with serfdom and slavery, their unpaid work, and their end (ADR-058 to ADR-060). Save version 10. Nobody on the shipped map is a serf or enslaved: tests on a small world show the rules. The operator saw F6, F7, and F8 on macOS.
- #41: people live on a job, a state office, the army, service, a plot, or property; owners rescue and build with their own money; people learn trades; unplayed countries set their taxes; `--play <country|nobody>` (ADR-055 to ADR-057).
- #17, first step: all figures of a full-size world come from one look at it (ADR-054). A snapshot takes 0.20–0.35 s in a Linux container instead of 227 s, the weekly history 0.20–0.30 s; on the operator's Mac 0.075 s and 0.069 s. The gate allows 1 s for each. Figures, hashes, and saves of the shipped map did not change.
- Full size (2,500 nodes, 6,000 links, 50 goods; made up in `crates/sim/tests/common/world_scale.rs`), one core: a week takes 0.41 s on the operator's Mac (Apple M5 Pro), which keeps up with speed 3 but not 4, and 0.5–1.6 s in a Linux container. A quiet day takes about 1 ms in the container.
- 10-year CLI hash (seed 42): `f24a94c6f94d265e8b2a63d5e168a79ea01dbbaf9013ab6fd2a77c2c81b62eb4` (`data hash: 7647fd59fbad0b2b7d585a48548fc93adcb62b6513c8df1db068345a0dfe91d0`, `0.22 s` on Linux).

## Open problems
| problem | impact | evidence |
|---|---|---|
| A full-size week takes 0.41 s on an M5 Pro | Speeds 4 and 5 run slower than labeled once #17 ships the full map | ADR-053; `cargo bench -p sim --bench tick -- full_size` |
| History of a full-size world fills the memory | Ten years hold 522 values of 1.18 million figures: 4.9 GB, at 9.4 MB a week. Has to be solved before the full map is played for long | Calculated from `crates/defs/src/history.rs` (8 bytes a value); outside the locks of the first step |
| A full-size snapshot still holds 1.18 million figures | Speed 3 cannot keep to 0.7 s a week with seven of them: on the Mac a week takes about 1.0 s. A frame that lets go of the last copy of one has to clear it away, about 50 ms in a container | ADR-054; needs figures on demand, which changes the snapshot contract |
| Transit pacts double the time of a full-size market day | 150 of them (600 pacts in all) take it from 1.4 to 2.5 s in a container, above the 2.3 s of ADR-053, whose test has no pacts | Both worlds side by side, weeks 5 and 6; goods that may go on keep a place for each origin |
| A slow market day is not made up for | The pacer drops the delay, so the six quiet days after it still take their full time | `Pacer::ticked` in `crates/runner/src/pacing.rs` |
| An idle France can fall into a debt it cannot grow out of | Seed 3 owes 4.6 years of revenue from 1906 on, above the 3.5 of ADR-064, so the `stability` stage fails | 3 of 60 seeds; relief that falls to 10% once all taxes are at their ceilings ends it (at most 1.7 years) |
| More people stay on the land by 1914 than in history | Industry grows too slowly to take them in. In Britain and France the share even rises from 1836 | ADR-058; #46 and the balance pass |
| An idle France or Prussia misses the targets of #41 | They are for an idle Britain. An idle France loses provinces and ends with 88% (79–98) of its people, 20% (11–33) of its workers without a living; an idle Prussia ends with 108% (100–118) and 15% (7–21) | 20 seeds each, since #45 |
| Most prices rest near 63% of base, with spikes | Traders stock two weeks of demand (`stock_weeks`), but the price formula weighs that against one week, so a full market sits at 62.5%. Goods arrive in lumps, so a missed week makes a spike. Makers earn less for it | Sales-weighted price to 1914 is 0.78 of base since #41 (20 seeds), 0.64 before. With 1 week it was 0.82, with 3 weeks 0.59 |
| Before the first market day, almost everyone shows as without a living | A campaign opens with 95.7% in Britain, because nobody was hired yet; after a week it is 15% | Operator's screenshot of 1 Jan 1836; could show no value until then (`crates/app`) |
| A good that nobody makes or wants at a node shows its base price | Machinery at London reads £120.00 forever, as if it were traded | Screens could say "no trade" (`crates/app`) |
| Rivals act deterministically across seeds | France always issues first demand on `1 Sep 1840` across seeds 0–19 (ADR-043 #2) | 20-seed telemetry |
| No save/load, country picker, or seed picker UI | Seed 42 always, and another country only by `--play`. A start screen needs the operator's approval | `crates/app/src/app.rs`, `treasury.rs` |
| `ui::tests::movement` expects Liverpool shipyard to finish before London | Tuned `data/scenario.ron` sets Liverpool `2` / London `1`; test should explicitly pick the yard or wait for Liverpool | `crates/app/src/ui/tests/movement.rs:56` |

## Deferred
| item | reason |
|---|---|
| Move optional `economy.ron`, `governance.ron`, `military.ron`, `diplomacy.ron`, and `ai.ron` to required in `data/` | `economy.ron` and `ai.ron` now live in `data/`; removing built-in fallbacks requires `crates/defs` |
| Figures only for what is on screen; labels out of sight | Phase 2 `#17`; the first needs the operator's approval |
| Unused workspace dep `rand`; build time per link mode | `Cargo.toml` outside `#16` lock |
