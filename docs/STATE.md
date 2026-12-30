# STATE
Snapshot, not a log. Overwrite fields; history is in git.

focus: "#58 Grouped alerts landed (PR #60), after #18 (PR #59)."
phase: Phase 2 — World Scale & Depth (active)
active_locks: none
next_issue: "#19 — Expanded Great-Power Diplomacy, Concert of Europe & Crisis Escalation"
next_step: "#19 (Claude, high-reasoning)."
awaiting_operator: "The operator checked #47 and approved it, without a frame time. Still open: `F12` at or below 8.3 ms on macOS with `F2` open on World (`cargo run --release -p app`); and the decision on ADR-054 on-demand snapshots."

## Last Completed
- #58: alerts by kind of problem on `F1`, in the top bar, in the event log, and for the sound; foreign pacts hidden unless asked for (ADR-073; PR #60). No change to saves or the state hash.
- #18: 43-tech 4-era (1836–1914) tech tree (`TechDef.era` 1–4), 35-component naval/army catalog, 26 Era 2–4 Earth production methods, `data/governance.ron` era laws/schools/bonuses, save v13 migration + `save_v13.bin` fixture, 20-seed 78-year Era 4 & anti-deflation suite (ADR-072).
- 1-year Earth CLI hash (`--release --years 1 --seed 42`): `eafdc7180abe3e7b3089883802377eab5048ec6be6639707bfe4979e77976692` (`data hash: 55eebec329d522f026db7f86989e8b73ae8e95ea286381c94c0c70402bf952b8`, `59.2 s` on Linux).
- #54: history in 52 weeks and then 36 quarters, with lists of measures shared by kind. At most 1.26 GB at full size instead of ~12 GB; no change to saves or the state hash (ADR-071; PR #57).
- #47: companies over several nodes, national carriers, profit tax, subsidies, charters, law on business, `F2` Companies and `M` for the map (ADR-067 to ADR-070; PR #56; save version 12). Crews get 92% of fares and rulers of a market hold back at most 4%; 85% and 15% broke the target for French transport, and the operator approved the change (ADR-069).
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
| Rivals repeat a refused offer every six months | Britain has 19 offers open after a year on the Earth map | `proposal_months` in `data/ai.ron`; could go with `#19` |
| Rivals act deterministically across seeds | France issues first demand on same date across seeds 0–19 | 20-seed telemetry |
| No save/load, country picker, or seed picker UI | Requires `--play` CLI flag; start screen needs operator approval | `crates/app/src/app.rs` |

## Deferred
| item | reason |
|---|---|
| Move optional `economy/governance/military/diplomacy/ai.ron` to required | Needs `crates/defs` fallback removal |
| On-demand snapshot figures (only on-screen measures) | Awaits operator approval (changes `crates/defs`, `crates/app`) |
| Unused workspace dep `rand`; build time per link mode | `Cargo.toml` outside `#16`/`#17` locks |
| Full-Earth 1914 balance & historical 1836 debts | Deferred to `#50` per ADR-061 and ADR-066 |
| Splitting `crates/sim` into crates | `cargo check` of it takes 11 s, and its parts share `State`, whose internals would become public. Worth it once checks slow the fast gate past its 30 s, or two agents often need the crate at once |
