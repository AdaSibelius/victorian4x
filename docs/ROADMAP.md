# ROADMAP
Exit criteria are observable by the operator. Canonical product spec: `docs/DESIGN_BRIEF.md` (v3). Locked creative pillars: `docs/DESIGN_INTENT.md` (`D1`–`D7`). One active phase at a time.

## Phase Summary

| Phase | Goal | Exit Criteria | Status |
|---|---|---|---|
| **Phase 0** | Governance, Roadmap & Workspace Scaffold | `Cargo.toml` 5-crate skeleton present; `AGENTS.md`, `CLAUDE.md`, `docs/ROADMAP.md`, `docs/STATE.md`, and `docs/DECISIONS.md` committed; GitHub labels & issues `#1`–`#19` created; full gate passes | done |
| **Phase 1** | Vertical Slice — North Atlantic & Channel 1836 (`M0`–`M9`, 3 Great Powers + 2 Frontiers, ~12 nodes, 10 goods) | All 7 key acceptance gates below pass across `#1`–`#15`, including `< 1s` cold start, `<= 8.3 ms` p95 frame work time, deterministic `cli` hash & replay, economic/political/tech/ship/diplomacy/conquest tests, and 50-year / 20-seed stability | merged; macOS checks done |
| **Phase 2** | World Scale & Depth (`#16`–`#19`, `#41`–`#47`, `#61`, `#50`, `#75`–`#82`, `#86`–`#95`) | Full Earth map (~2,500 nodes, ~6,000 links, 50 goods), 1836–1914 tech & Great-Power diplomacy (`#16`–`#19` done); UI consistency & bugfixes (`#71`, `#75` done); playable Start Screen & Save/Load (`#76` done); Earth Speed (`#77`, `#78` done); balance pass (`#79`–`#82`, `#86`, `#89` done); remaining military depth (`#87`, `#88`) and Earth-scale perf, ergonomics & sim-invariant follow-ups (`#90`–`#95`) | active |
| **Phase 3** | Deeper Governance & Polish (Planned) | Expanded Victoria-3-style law categories, governance/rail/save-v17 design decisions (`#96`–`#98`), and `crates/defs` optional `.ron` fallback removal; starts only after operator approval (`AGENTS.md` §6) | planned |

---

## Phase 0 — Governance & Workspace Scaffold (Complete)

- Initial 5-crate Rust workspace scaffold (`crates/defs`, `crates/sim`, `crates/runner`, `crates/app`, `crates/cli`), `scripts/verify.py`, `scripts/gate.json`, `scripts/land.py`, `.githooks/pre-push`, and `.claude/` guardrails initialized in `64a4f58`.
- Shared multi-agent governance updated: `AGENTS.md` (crate locks, verification gate, Mandatory Handoff Protocol), `CLAUDE.md` (concise bootstrap), `docs/ROADMAP.md`, `docs/STATE.md`, and `docs/DECISIONS.md` (`ADR-001`–`ADR-010`).
- GitHub labels and backlog issues `#1`–`#19` created in dependency order.

---

## Phase 1 — Vertical Slice: North Atlantic & Channel 1836 (`M0`–`M9`)

Theater: **Britain** (London, Manchester, Liverpool, Wigan), **France** (Paris, Le Havre, Lille), **Prussia** (Berlin, Hamburg, Ruhr), and **2 Uncolonized Frontiers** (West African Coast, Cape Outpost). Goods (10): Grain, Coal, Timber, Raw Cotton, Cloth, Clothing, Iron, Machinery, Arms/Munitions, Fine Goods.

| Issue | Milestone | Crate Lock | Dependencies | Recommended Agent & Tier |
|---|---|---|---|---|
| `#1` | **M0** Native Shell, Pinned Deps & Runner | `Cargo.toml`, `crates/defs`, `crates/sim`, `crates/runner`, `crates/app` | None | **Claude** (high-reasoning) |
| `#2` | **M1a** Core `defs` Contracts & `cli` Hash Harness | `crates/defs`, `crates/sim`, `crates/cli` | `#1` | **Claude** (high-reasoning) |
| `#3` | **M1b** North Atlantic 1836 Scenario (`data/*.ron`) | `data/` | `#2` | **Gemini** (balanced/fast) |
| `#4` | **M2** Nodal Economy, Construction, Pops & Wear | `crates/defs`, `crates/sim` | `#2`, `#3` | **Claude** (high-reasoning) |
| `#5` | **M3** Freight Graph, Arbitrage, Tariffs & Congestion | `crates/defs`, `crates/sim` | `#4` | **Claude** (high-reasoning) |
| `#6` | **M4** Docked Ledgers (`F1`, `F3`–`F6`, `F8`) & Inspector | `crates/defs`, `crates/sim`, `crates/runner`, `crates/app` | `#5` | **Claude** (high-reasoning) |
| `#7` | **M5** Persistent Map, 6 Lenses, Cross-Highlight & UX | `crates/app` | `#6` | **Gemini** (high-reasoning UI) |
| `#8` | **M6a** Politics, Research & Colonization (`sim`) | `crates/defs`, `crates/sim` | `#4`, `#5` | **Claude** (high-reasoning) |
| `#9` | **M6b** Politics (`F7`) & Research/Log (`F11`) Screens | `crates/runner`, `crates/app` | `#6`, `#8` | **Gemini** (balanced) |
| `#10` | **M7a** Component Math, Shipyards & Unit Supply (`sim`) | `crates/defs`, `crates/sim` | `#5`, `#8` | **Claude** (high-reasoning) |
| `#11` | **M7b** Ship/Military Designer UI (`F9`) & Balance | `crates/runner`, `crates/app`, `data/` | `#6`, `#10` | **Gemini** (high-reasoning UI) |
| `#12` | **M8a** Diplomacy, Treaties, War, Blockades & Conquest (`sim`) | `crates/defs`, `crates/sim` | `#8`, `#10` | **Claude** (high-reasoning) |
| `#13` | **M8b** AI Country Loop & Diplomacy Console (`F10`) | `crates/sim`, `crates/runner`, `crates/app` | `#9`, `#12` | **Claude** (high-reasoning) |
| `#14` | **M9a** Benchmarks, 500-Row Stress & 50y/20-Seed QA | `crates/sim`, `crates/cli`, `crates/app` | `#7`, `#11`, `#13` | **Claude** (high-reasoning) |
| `#15` | **M9b** Balance Tuning, UX Audit & `README.md` | `data/`, `README.md`, `docs/` | `#14` | **Gemini** (balanced) |

### Phase 1 Issue Acceptance Criteria

- **`#1` (M0 — Claude, high-reasoning):** Single pinned minor version across `eframe`, `egui`, `egui_extras`, and `egui_plot`; `crates/runner` thread swaps `Arc<Snapshot>` via `arc-swap` on `crossbeam-channel` commands; single-window shell (top bar, persistent map slot, collapsible Inspector, bottom Event Log, `F12` p95 frame-work-time overlay); full gate passes; macOS GUI checklist logged in `docs/STATE.md`.
- **`#2` (M1a — Claude, high-reasoning):** Typed IDs (`CountryId`–`FrontId`), `.ron` edge validator rejecting bad refs, SoA `sim::World`, single `ChaCha8Rng`, fixed daily tick skeleton, versioned `postcard` save + command-log contract, and `cli` reproducing `blake3` hashes across repeat runs and replay.
- **`#3` (M1b — Gemini, balanced/fast):** Valid `data/*.ron` for 10 goods, 12-node theater (Britain, France, Prussia, West African Coast, Cape Outpost), links with schematic coordinates, professions, IGs, buildings/methods, starter tech tree, and ship/army components; `cli --years 10 --seed 42` loads and runs `< 2s`.
- **`#4` (M2 — Claude, high-reasoning):** Locked production, bounded market clearing, priority fill, new-price cash settlement, construction queues, active (`2%/month`) vs. buffered upgrade (`0%`) equipment wear, yearly harvest index, and `explain_*` functions accurate within `0.01`.
- **`#5` (M3 — Claude, high-reasoning):** Floyd-Warshall routing (`<= 50` nodes, max 3 hops; replaced in `#16`), profitable arbitrage capped by link capacity, daily shipment transit, congestion surcharge above `90%` load, bilateral border tariffs, link upgrades, blockade multiplier hook, and `explain_*` derivations.
- **`#6` (M4 — Claude, high-reasoning):** `Snapshot` + weekly `Arc<History>`, unified `Selection` + Watch List, virtualized `TableBuilder::rows` ledgers (`F1`, `F3`–`F6`, `F8`), and collapsible right Inspector drawer (`Vec<Term>` clickable terms + 10-year `egui_plot` sparklines) reproducing every cell within `0.01`.
- **`#7` (M5 — Gemini, high-reasoning UI):** Live persistent schematic map (full-screen toggle, `F2` then and `M` since `#47`), all 6 lenses (Political, Price of Good X, Shortage, Freight Load, SoL, Military Supply/Fronts), bidirectional map-to-table cross-highlighting, `⌘K` palette, `⌘[`/`⌘]` history, filterable Event Log strip, mutable audio cues (`D7`), and Retina readability polish.
- **`#8` (M6a — Claude, high-reasoning):** Monthly IG clout/approval, modifiable laws, 3-branch tech tree unlocking methods/components/laws, and frontier colonization consuming bureaucracy/supply; proves Gate #4 (tariff -> price -> real wage -> IG approval), Gate #5 part 1 (tech unlock), and Gate #6 part 2 (colonization transfer).
- **`#9` (M6b — Gemini, balanced):** `crates/runner` projection and docked `F7` (Politics & Laws) + `F11` (Research & Event Log) screens with clickable Inspector breakdowns, law/tech command dispatch, and live top-bar Bureaucracy, Research, and Unrest indicators.
- **`#10` (M7a — Claude, high-reasoning):** Aurora-style warship/army component validation and stat math, shipyard/arsenal queues consuming freight-delivered Iron/Machinery/Arms, coaling range & priority-2 supply draw, readiness decay, and `explain_*` derivations; proves Gate #5 part 2.
- **`#11` (M7b — Gemini, high-reasoning UI):** `F9` Designs & Forces split-pane component designer UI, shipyard assignment, fleet/army supply table, and tuned 1836–1860 component stats/costs in `data/*.ron`.
- **`#12` (M8a — Claude, high-reasoning):** Bilateral treaties (trade, transit/port, defensive, alliance), diplomatic plays, daily supply-driven front warfare, naval blockades, peace-treaty conquest/node transfer, and `explain_*` warscore/acceptance; proves Gate #6 parts 1 and 3.
- **`#13` (M8b — Claude, high-reasoning):** Deterministic monthly AI loop (`crates/sim/src/ai.rs`) for France and Prussia, `crates/runner` projection, `F10` Diplomacy & Colonization console, and live Military lens / Diplomatic alerts.
- **`#14` (M9a — Claude, high-reasoning):** `criterion` tick benchmarks, `--stress` 500-row virtualized table test mode, 50-year / 20-seed zero-NaN boundedness & replay suite, `postcard` save/load round-trip fixture, and `cli --years 10 --seed 42` verified `< 2s`.
- **`#15` (M9b — Gemini, balanced):** Tuned `data/*.ron` balance across 20 QA seeds, structured UX audit against `D1`–`D7` and `F1`–`F11`, and accurate `README.md`.

### Phase 1 Key Acceptance Gates (`docs/DESIGN_BRIEF.md`)

1. Cold start `< 1s`; at speed 5, CPU/GPU frame work time `<= 8.3 ms` p95 (independent of external monitor vsync).
2. `cli --years 10 --seed 42` finishes in `< 2s` with a reproducible `blake3` hash; command-log replay matches the hash.
3. Every numeric cell opens a clickable breakdown reproducing the displayed value within `0.01`.
4. Raising grain tariff raises domestic grain price, lowers Workingmen's real wage, and shifts IG approvals (test).
5. Researching Steam Turbines or Power Looms unlocks the component/method; building a ship or upgrading a mill consumes real Iron/Machinery via freight (test).
6. Signing a trade treaty lowers bilateral tariffs; colonizing a frontier transfers ownership; winning a war transfers a contested node and reroutes freight/markets (integration tests).
7. `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` all pass.

---

## Phase 2 — World Scale & Depth (Tracking Epics & Remaining Issues)

| Issue | Epic / Issue | Status | Owned Crates | Dependencies | Recommended Agent & Tier |
|---|---|---|---|---|---|
| `#16` | Scalable World-Scale Freight Routing | done | `crates/sim`, `crates/cli` | `#14`, `#15` | **Claude** (high-reasoning) |
| `#17` | Full 1836–1914 Earth Map (~2,500 Nodes, ~6,000 Links, 50 Goods) | done | `data/`, `crates/defs`, `crates/app`, `crates/runner`, `crates/sim` | `#16` | **Gemini** (balanced/high-reasoning) |
| `#41` | Jobs and Hunger: Stop the Slow Decline of the Economy | done | `crates/sim`, `crates/defs`, `data/`, `crates/app` | `#16` | **Claude** (high-reasoning) |
| `#45` | Job Types and Terms of Work | done | `crates/sim`, `crates/defs`, `data/`, `crates/app` | `#41` | **Claude** (high-reasoning) |
| `#46` | Government Budget: Taxes, Spending, Bonds, and the Supply of Money | done | `crates/sim`, `crates/defs`, `data/`, `crates/app` | `#41`, `#45` | **Claude** (high-reasoning) |
| `#47` | Companies That Specialize, Freight and Shipping Included | done | `crates/sim`, `crates/defs`, `data/`, `crates/app` | `#45`, `#46` | **Claude** (high-reasoning) |
| `#18` | Full 1836–1914 Technology Tree, Industrial Eras & Hardware Components | done | `data/`, `crates/defs`, `crates/sim` | `#16`, `#17` | **Gemini** (balanced) |
| `#19` | Expanded Great-Power Diplomacy, Concert of Europe & Crisis Escalation | done | `crates/defs`, `crates/sim`, `crates/app` | `#16`, `#17` | **Claude** (high-reasoning) |
| `#61` | Grouped Tables & UI Consistency: `#69` (done), `#70` (done), `#71` (done) | done | `crates/app`, `docs/` | `#58` | **Claude** (high-reasoning) |
| `#75` | UI Honesty & Edge-Case Bugfixes (`F8`, `F10`, Map, Day-1 Display) | done | `crates/app`, `docs/` | `#71` | **Gemini** (balanced) |
| `#76` | Playability: Start Screen, Country/Seed Picker & Save/Load UI | done | `crates/app`, `crates/runner`, `docs/` | `#71` | **Claude** (high-reasoning) |
| `#77` | Earth Speed, Part A: Transit-Pact Market-Day Optimization & Pacer Catch-Up | done | `crates/sim`, `crates/runner`, `docs/` | None *(parallel with `#71`)* | **Claude** (high-reasoning) |
| `#78` | Earth Speed, Part B: Packed Snapshot Figures (`ADR-096`) | done | `crates/defs`, `crates/runner`, `crates/app`, `docs/` | `#71`, `#77` | **Claude** (high-reasoning) |
| `#79` | Pre-Balance Sim & AI Fixes: Seed Variance, Price Formula & Earth Crisis Timing | done | `crates/sim`, `crates/defs`, `docs/` | None *(serial with `#77`)* | **Claude** (high-reasoning) |
| `#50` | Balance Pass (Parent Epic): `#80` (Part A, done), `#81` (Part B, done), `#86` (starting debts, save v15, done), `#82` (Part C, done), `#89` (Part D, save v16, done) | done | `data/`, `scripts/earth/`, `crates/sim`, `docs/` | `#79` | **Claude** (high-reasoning) |
| `#87` | Armies: Decide Their Depth, Then Start 1836 From the Raw Table | open *(design)* | `crates/sim`, `data/` | `#80` | **Claude** (high-reasoning) |
| `#88` | Navies: Decide Their Depth, Then Start 1836 From the Raw Table | open *(design)* | `crates/sim`, `data/` | `#87` | **Claude** (high-reasoning) |
| `#90` | Runner Snapshot Caching, Command Draining, Stuck Refusals & Background Drop | open | `crates/runner`, `crates/app` | None | **Claude** (high-reasoning) |
| `#91` | Earth-Scale UI Frame-Budget Hotspots & ABA-Safe Caches | open | `crates/app`, `crates/defs` | `#90` *(serial on `app`)* | **Claude** (high-reasoning) |
| `#92` | Earth-Scale Ledger Ergonomics: Searchable Construction, Bulk Methods & Grouped Tariffs | open | `crates/app` | `#91` *(serial on `app`)* | **Gemini** (balanced) |
| `#93` | Map Navigation, LOD Visibility & Feedback-Loop Honesty | open | `crates/app`, `docs/` | `#91` *(serial on `app`)* | **Gemini** (balanced) |
| `#94` | Sovereign Debt, Same-Day Command Invariants, Cession & Schema Validation Fixes | open | `crates/sim`, `crates/defs`, `docs/` | None *(parallel with `app`)* | **Claude** (high-reasoning) |
| `#95` | Earth Plausibility Fixes: Maritime Threat Range, Serfdom Shock & Port/Shipyard Methods | open | `crates/sim`, `data/`, `docs/` | `#94` *(serial on `sim`)* | **Claude** (high-reasoning) |

### Completed Phase 2 Foundations
- **`#16` (done; ADR-053):** One Dijkstra search per good from all sellers at once, repaired only where capacity/prices changed, replaces Floyd-Warshall at 2,500-node / 6,000-link / 50-good scale.
- **`#17` (done; ADR-054, ADR-066):** Full 1836–1914 Earth map (~2,500 nodes, ~6,000 links, 50 goods, Suez/Panama canals, global powers, spatial LOD renderer) plus indexed `sim::Overview` snapshot projection.
- **`#41`, `#45`, `#46`, `#47` (done; ADR-055–065, ADR-067–070):** Livelihoods, terms of work (tenants/serfs/slavery/emigration), government budgets/bonds/bank notes, and multi-node specialized companies & national carriers.
- **`#18`, `#19` (done; ADR-071–078):** Tiered history memory bound, 1836–1914 tech eras & components, Great-Power crises/conferences/spheres/customs unions/debt & gunboat pressure, `F10` Concert, and save v14.
- **`#61` parts `#69` & `#70` (done; ADR-082–083), plus gate/perf refactor (PR `#74`; ADR-084):** Shared grouped tables across `F1`–`F6` with cached per-snapshot ordering, scoped per-stage gate `inputs` (`--if-changed`), and a dedicated `--perf` tier.
- **`#71` (done, finishes `#61`; ADR-085):** One set of widths, words ("Place", never "Node"), and colors on all screens, `F9` and `F10` Concert without overlaps, and a top bar in two rows at 1280×720.
- **`#75` (done; ADR-086):** Six UI honesty bugs: `F8` bankruptcy and lender rate, necessities `Excise` link, living display before day 7, price of untraded goods, map labels just outside the view, and the give-in button for whoever started a crisis.
- **`#76` (done; ADR-095):** Start screen with map, country, and seed, saves in a folder of the player, and autosaves; save v16 unchanged.
- **`#77` & `#78` (done; ADR-087, ADR-096), Earth Speed:** Part A (`#77`) optimized 150-transit-pact market days and added `Pacer::ticked` catch-up with unchanged 1-year state hash; Part B (`#78`) packed the figures of a snapshot into flat arrays, cutting build time by a third, free time to ~1.6 ms, and flat-World `F3` first frame from 23 to 9 ms.
- **`#79` (done; ADR-088):** The seed decides when rivals act, a usual reserve of half a week no longer lowers prices, wages follow the new normal prices, and trade pacts leave room for crises on Earth from 1836 on.
- **`#50` Balance Pass (`#80`, `#81`, `#86`, `#82`, `#89` — all done; ADR-089–094):** 20-seed average targets (`ADR-064`) across 78-year `data/north_atlantic/` and 1–3 year Earth: sourced 1836 forces & yard staffing (`#80`), employment/SoL/unrest/abolition (`#81`), sourced 1836 starting debts (`#86`, save v15), slice budget & crisis targets (`#82`), and rival subsidies/charters plus Earth debt targets (`#89`, save v16).

### Remaining Phase 2 Scope
- **Military & Naval Depth (`#87`, `#88`):** Awaiting operator design approval before code or `data/` edits.
- **Earth Perf, Ergonomics & Sim-Invariant Follow-Ups (`#90`–`#95`):** Zero-save-bump fixes for runner snapshot caching & stuck refusals (`#90`), Earth Inspector/Map/Palette frame-budget hotspots (`#91`), searchable construction/bulk methods/grouped tariffs (`#92`), Map navigation/LOD/feedback honesty (`#93`), sovereign debt/cession/schema validation invariants (`#94`), and Earth plausibility fixes (`#95`).

---

## Phase 3 — Deeper Governance & Polish (Planned)

Starts only after Phase 2 exit criteria are met and operator approves (`AGENTS.md` §6):
- **Governance depth & expanded law categories (`#96`):** Victoria-3-style variations per category (trade, taxation, colonies, land, labor, business, plus tax limits, poor relief, schools, and note-issuing central bank) and concrete mechanics for unrest, funded-official bureaucracy, and schools.
- **Dynamic infrastructure (`#97`):** New railway link construction and era-gated Suez/Panama canal projects.
- **Save `v17` infrastructure batch (`#98`):** Lightweight save headers for fast Load-dialog listing, immutable Event Log entries (plus tech/law/construction milestones), and post-load `History` / RAM diet.
- **Schema & workspace hygiene:** Move all 8 optional `.ron` files (`economy`, `governance`, `military`, `diplomacy`, `ai`, `livelihoods`, `budget`, `companies`) to required in `crates/defs` (removing built-in fallbacks), and evaluate splitting `crates/sim` only if fast checks exceed budget or crate locks frequently collide.

