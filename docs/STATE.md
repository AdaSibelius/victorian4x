# STATE
Snapshot, not a log. Overwrite fields; history is in git.

focus: "#17 Full 1836–1914 Earth Map complete on branch agy/earth-map-17 (PR open, awaiting operator review & macOS check)."
phase: Phase 2 — World Scale & Depth (active)
active_locks: none (branch agy/earth-map-17 open for review; merge gated on operator go-ahead)
next_issue: "#47 — Companies That Specialize, Freight and Shipping Included, and How Taxes Shape Them (or #18 Tech Tree)"
next_step: "Operator reviews PR for #17 and runs macOS checklist below; then #47 (Claude, high-reasoning) or #18 (Gemini, balanced)."
awaiting_operator: "PR review/merge go-ahead for #17; ADR-054 time limits / on-demand snapshots; macOS GUI checks (built, not yet seen running): (1) Run `cargo run --release -p app`, verify cold start < 1s and 2,500-node Earth map fits screen cleanly; (2) Pan/zoom across Europe, Asia, Americas, verify World->Regional->Local LOD transitions and F12 p95 <= 8.3 ms; (3) Cycle all 6 map lenses (Political, Price, Shortage, Freight Load, SoL, Military), verify legends and hover/click Inspector derivations; (4) Unpause speed 2–3 for 4 weeks, verify live updates, no freezes, and Russia/US/Spain serfdom/slavery labels on F6/F7; (5) Send back F12 p95 screenshot or any console warnings."

## Last Completed
- #17 (map data + scalable renderer, ADR-066): 2,500 named Earth nodes (298 Frontiers), 6,145 links (Suez/Panama overland portages), 56 historical 1836 countries, 50 goods, 40 buildings, 71 methods, 1:50 pop scale (~21.62M sim pops), zero starting debt with 13-week treasuries. Phase 1 12-node slice preserved in `data/north_atlantic/`. Static `MapIndex` spatial grid + 3-tier LOD + frustum culling + snapshot caches in `crates/app`: release p95 `4.24 ms` (`1.70 ms` median, `4.45 ms` max) across all 6 lenses × 3 zooms. Multi-seed (`0, 1, 2` × 1y + `42` × 2y in gate; all 4 × 2y and `42` × 3y verified) Earth stability + save/replay pass; zero save fixture changes (save version 11).
- 1-year Earth CLI hash (`--release --years 1 --seed 42`): `58209dd3890bf7801def6d06d1fef5833a2d68ee7a54d5cb27cf1324023ca057` (`data hash: 4b013da89cbfa7adb42b1a1b1a2ab4fea22819b0f727af644d89ceebc8080dde`, `86.74 s` on Linux).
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
