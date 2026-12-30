# STATE
Snapshot, not a log. Overwrite fields; history is in git.

focus: "#47 Companies, carriers, and taxes on profits complete on branch claude/wonderful-johnson-50pjwe (PR open, awaiting operator review)."
phase: Phase 2 — World Scale & Depth (active)
active_locks: none (branch claude/wonderful-johnson-50pjwe open for review; merge gated on operator go-ahead)
next_issue: "#54 — Tiered History: Bound the Memory of a Long Campaign (or #18 Tech Tree)"
next_step: "Operator reviews the PR for #47, decides on the two changed numbers (ADR-069), and runs the macOS checks below; after the merge #54 (Claude, high-reasoning), then #18 (Gemini, balanced)."
awaiting_operator: "#47 on macOS, `cargo run --release -p app`: (1) `F2` opens Companies, `M` closes the docked pane, `F2` again brings it back; (2) after some months at speed 5, British companies are listed beside the carriers, and a click on Profit or Market share opens terms that add up; (3) `Grant` a charter: the fee leaves the company, shows in `F8`, and the row counts the days; (4) set Tax on profits to 20% in `F8`: next week its line in the ledger is above zero; (5) `F12` stays at or below 8.3 ms with `F2` open on World. Send back a screenshot of (2) and (5). All but (5) were seen in a Linux container with a software renderer or are covered by tests. Also pending: ADR-054 time limits / on-demand snapshots."

## Last Completed
- #47: companies over several nodes, national carriers, profit tax, subsidies, charters, law on business, `F2` Companies and `M` for the map (ADR-067 to ADR-070; save version 12). Crews get 92% of fares and rulers of a market hold back at most 4%, not the approved 85% and 15%, because those broke the target for French transport (ADR-069).
- 1-year Earth CLI hash (`--release --years 1 --seed 42`): `35ca18189a4b96f7784794186f53d058ac26ad41d8d575f7a733cb2f3956aa07` (`data hash: 27fd43f888b715218dc9d3669764ff26e03196ca6436bde17044167112abd800`, `49 s` on Linux).
- #17: 2,500-node Earth map, 56 countries, 50 goods, coastlines, LOD renderer (ADR-066; PR #53).
- #46: land tax, two excises, port dues, poor relief, schools, bonds, bankruptcy, autonomous treasuries, banks, price levels (ADR-061 to ADR-065; PR #52; save version 11).
- #45: transport/builders/tenants/serfs/slavery/emigration (ADR-058 to ADR-060; save version 10).
- #41: livings, owner rescue/building, trade learning, rival taxes, `--play` (ADR-055 to ADR-057).
- #17 first step: single-pass full-size snapshot projection in 0.075 s on Mac / 0.20–0.35 s on Linux (ADR-054).

## Open problems
| problem | impact | evidence |
|---|---|---|
| F8 says nothing about a bankruptcy | Only event log does, and "Lenders ask for" shows a rate while nobody lends | Review of #46; `crates/app/src/ui/ledgers/budget_panel.rs` |
| "Excise" in what people live on always opens comforts rate | Wrong for people who paid necessities excise | Review of #46; `crates/app/src/facts/behind.rs` |
| A full-size week takes ~0.41 s on M5 Pro (~1.6 s on Linux) | Speeds 4–5 run slower than labeled on full Earth map | ADR-053; `cli --years 1` (86.7 s on Linux) |
| History of a full-size world fills memory | 10 years of 1.18M figures ≈ 4.9 GB at 9.4 MB/week | `crates/defs/src/history.rs`; needs sparse/on-demand figures |
| A full-size snapshot still holds ~1.18M figures | Speed 3 drops behind; dropping last Arc copy costs ~50 ms in container | ADR-054; awaits operator decision on on-demand snapshots |
| Transit pacts double full-size market day time | 150 transit pacts lift market day from 1.4 s to 2.5 s in container | Benchmark comparison, weeks 5–6 |
| A slow market day is not made up for | Pacer drops delay; quiet days still wait full interval | `Pacer::ticked` in `crates/runner/src/pacing.rs` |
| More people stay on land by 1914 than in history | Industry grows too slowly; deferred to `#50` balance pass | ADR-058; 20-seed slice runs |
| An idle France or Prussia misses `#41` slice targets | Slice targets tuned for idle Britain; full-Earth 1914 balance belongs to `#50` | 20 seeds each on `data/north_atlantic/` |
| Most prices rest near 63%–80% of base with lump spikes | Two-week trader stock vs one-week price formula | Sales-weighted price telemetry |
| Before first market day, pops show without a living | Opens ~95% idle until day 7 (`crates/app` display) | Operator screenshot of 1 Jan 1836 |
| Untraded goods at a node show base price | Displays base price as if traded (`crates/app`) | Inspection of market ledger |
| Country names and link badges just outside of the view may crowd its edge on small maps | Place names are left out there, these are not | Review of #47; `crates/app/src/ui/map/annotate.rs` |
| Rivals never subsidize companies or grant charters | Only players use these two levers | `crates/sim/src/ai/`; belongs to the balance pass `#50` |
| Rivals act deterministically across seeds | France issues first demand on same date across seeds 0–19 | 20-seed telemetry |
| No save/load, country picker, or seed picker UI | Requires `--play` CLI flag; start screen needs operator approval | `crates/app/src/app.rs` |

## Deferred
| item | reason |
|---|---|
| Move optional `economy/governance/military/diplomacy/ai.ron` to required | Needs `crates/defs` fallback removal |
| On-demand snapshot figures (only on-screen measures) | Awaits operator approval (changes `crates/defs`, `crates/app`) |
| Unused workspace dep `rand`; build time per link mode | `Cargo.toml` outside `#16`/`#17` locks |
| Full-Earth 1914 balance & historical 1836 debts | Deferred to `#50` per ADR-061 and ADR-066 |
| #54 tiered history | Reviewed and ready once #47 is merged; the sparkline stays at ten years. Measured on the Earth map: 23.8 MB/week, so ~12 GB in ten years, not 4.9; more than half are copies of the list of measures. Does not block `#50`: batch runs keep no history |
| Splitting `crates/sim` into crates | `cargo check` of it takes 11 s, and its parts share `State`, whose internals would become public. Worth it once checks slow the fast gate past its 30 s, or two agents often need the crate at once |
