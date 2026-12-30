# STATE
Snapshot, not a log. Overwrite fields; history is in git.

focus: "#17 Full 1836–1914 Earth Map complete on branch agy/earth-map-17 (PR open, awaiting operator review & macOS check)."
phase: Phase 2 — World Scale & Depth (active)
active_locks: none (branch agy/earth-map-17 open for review; merge gated on operator go-ahead)
next_issue: "#47 — Companies That Specialize, Freight and Shipping Included, and How Taxes Shape Them (or #18 Tech Tree)"
next_step: "Operator reviews PR for #17 and runs macOS checklist below; then #47 (Claude, high-reasoning) or #18 (Gemini, balanced)."
awaiting_operator: "PR #53 visual re-check & merge go-ahead for #17 (macOS Speed 5 F12 already verified <= 8.3 ms: 7.65 ms CPU / 3.66 ms GPU): (1) Pull agy/earth-map-17 and run `cargo run --release -p app` to confirm Natural Earth 110m coastlines, zero halo bloom bleed, and clean city names/placement; (2) Spot-check `Own country` F6 Population sorted by People on `--play united_states` / `--play spain` to confirm Enslaved farmers/laborers rows; (3) Give merge go-ahead for PR #53. Also pending: ADR-054 time limits / on-demand snapshots; #54: sparkline stays at ten years (recommended, ~0.9 GB) or covers the whole campaign (~3.8 GB)?"

## Last Completed
- #17 (map data + scalable renderer, ADR-066): 2,500 uniquely named Earth nodes (0 numeric suffixes; 298 Frontiers; 350+ exact historical city coords + Natural Earth 110m land-mask snapping), 6,113 links (Suez/Panama overland portages), 56 historical 1836 countries, 50 goods, 40 buildings, 71 methods, 1:50 pop scale (~21.62M sim pops), zero starting debt with 13-week treasuries. Phase 1 12-node slice preserved in `data/north_atlantic/`. Embedded Natural Earth 110m landmass/lake meshes + coastline outlines (`coastlines.rs`), static `MapIndex` spatial grid + 3-tier LOD + frustum culling + non-bleeding Political link tinting + snapshot caches in `crates/app`: release p95 `3.61 ms` (`1.64 ms` median, `4.23 ms` max) across all 6 lenses × 3 zooms; macOS Metal Speed 5 observed `7.65 ms` CPU / `3.66 ms` GPU. Multi-seed Earth stability + save/replay pass; zero save fixture changes (save version 11).
- 1-year Earth CLI hash (`--release --years 1 --seed 42`): `09be55dd452c3c46db43326510fcfb354f4e81b1922605d22e869c09f429e79d` (`data hash: c479725f60de57a337e69f09e3ab483645acd98ca541108cea21560e0a6655b8`, `76.82 s` on Linux).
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
| Rivals act deterministically across seeds | France issues first demand on same date across seeds 0–19 | 20-seed telemetry |
| No save/load, country picker, or seed picker UI | Requires `--play` CLI flag; start screen needs operator approval | `crates/app/src/app.rs` |

## Deferred
| item | reason |
|---|---|
| Move optional `economy/governance/military/diplomacy/ai.ron` to required | Needs `crates/defs` fallback removal |
| On-demand snapshot figures (only on-screen measures) | Awaits operator approval (changes `crates/defs`, `crates/app`) |
| Unused workspace dep `rand`; build time per link mode | `Cargo.toml` outside `#16`/`#17` locks |
| Full-Earth 1914 balance & historical 1836 debts | Deferred to `#50` per ADR-061 and ADR-066 |
| #54 tiered history | Reviewed and ready; waits for #47's lock on `crates/defs` and `crates/app`. Measured on the Earth map: 23.8 MB/week, so ~12 GB in ten years, not 4.9; more than half are copies of the list of measures. Does not block `#50`: batch runs keep no history |
| Splitting `crates/sim` into crates | `cargo check` of it takes 11 s, and its parts share `State`, whose internals would become public. Worth it once checks slow the fast gate past its 30 s, or two agents often need the crate at once |
