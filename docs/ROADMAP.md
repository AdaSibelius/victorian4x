# ROADMAP
Exit criteria are observable by the operator. Canonical product spec: `docs/DESIGN_BRIEF.md` (v3). Locked creative pillars: `docs/DESIGN_INTENT.md` (`D1`–`D7`). One active phase at a time.

## Phase Summary

| Phase | Goal | Exit Criteria | Status |
|---|---|---|---|
| **Phase 0** | Governance, Roadmap & Workspace Scaffold | `Cargo.toml` 5-crate skeleton present; `AGENTS.md`, `CLAUDE.md`, `docs/ROADMAP.md`, `docs/STATE.md`, and `docs/DECISIONS.md` committed; GitHub labels & issues `#1`–`#19` created; full gate passes | done |
| **Phase 1** | Vertical Slice — North Atlantic & Channel 1836 (`M0`–`M9`, 3 Great Powers + 2 Frontiers, ~12 nodes, 10 goods) | All 7 key acceptance gates below pass across `#1`–`#15`, including `< 1s` cold start, `<= 8.3 ms` p95 frame work time, deterministic `cli` hash & replay, economic/political/tech/ship/diplomacy/conquest tests, and 50-year / 20-seed stability | merged; macOS checks done |
| **Phase 2** | World Scale & Depth (`#16`–`#19`, ~2,500 nodes, ~6,000 links, 50 goods, 1836–1914) | Deterministic freight routing keeps to the budgets of ADR-053 at full size; full Earth map renders at `<= 8.3 ms` p95 via LOD; full 1836–1914 tech tree and Great-Power crisis diplomacy pass 78-year multi-seed stability | active |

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

## Phase 2 — World Scale & Depth (Tracking Epics)

| Issue | Epic | Owned Crates | Dependencies | Recommended Agent & Tier |
|---|---|---|---|---|
| `#16` | Scalable World-Scale Freight Routing | `crates/sim`, `crates/cli` | `#14`, `#15` | **Claude** (high-reasoning) |
| `#17` | Full 1836–1914 Earth Map (~2,500 Nodes, ~6,000 Links, 50 Goods) | `data/`, `crates/defs`, `crates/app`; first step `crates/runner`, `crates/sim` | `#16` | **Gemini** (balanced/high-reasoning) |
| `#41` | Jobs and Hunger: Stop the Slow Decline of the Economy | `crates/sim`, `crates/defs`, `data/`, `crates/app` | `#16`, first step of `#17`; before the map data of `#17` | **Claude** (high-reasoning) |
| `#45` | Job Types and Terms of Work (Transport, Builders, Tenants, Serfs, Slavery, Emigration) | `crates/sim`, `crates/defs`, `data/`, `crates/app` | `#41`; before the map data of `#17` | **Claude** (high-reasoning) |
| `#46` | Government Budget: Taxes, Spending, Bonds, and the Supply of Money | `crates/sim`, `crates/defs`, `data/`, `crates/app` | `#41`, `#45`; before the map data of `#17` and before `#19` | **Claude** (high-reasoning) |
| `#47` | Companies That Specialize, Freight and Shipping Included, and How Taxes Shape Them | `crates/sim`, `crates/defs`, `data/`, `crates/app` | `#45`, `#46`; can follow the map data of `#17` | **Claude** (high-reasoning) |
| `#18` | Full 1836–1914 Technology Tree, Industrial Eras & Hardware Components | `data/`, `crates/defs`, `crates/sim` | `#16`, `#17` | **Gemini** (balanced) |
| `#19` | Expanded Great-Power Diplomacy, Concert of Europe & Crisis Escalation | `crates/defs`, `crates/sim`, `crates/app` | `#16`, `#17` | **Claude** (high-reasoning) |
| no issue yet | Categories of Laws With Variations, as Levers for the Player | `crates/defs`, `crates/sim`, `data/`, `crates/app` | `#46`; before the balance pass | **Claude** (high-reasoning) |
| `#50` | Balance Pass: Employment, Economies, Budgets, and Historical Shares | `data/`, `docs/`; rules only where a target cannot be met | `#46`, `#47`, `#17`, `#18`; after `#19` or beside it | **Claude** (high-reasoning) |
| `#61` | Lists on Earth With One Row for Each Group, in Three Parts: `#69` (`F1`, `F3`), `#70` (`F2`, `F4`–`F6`), `#71` (Look and Top Bar) | `crates/app`, `docs/` | `#58`; beside `#50` | **Claude** (high-reasoning) |

- **`#16`:** One search per good from all its sellers, repaired only where something changed, replaces Floyd-Warshall (ADR-053). Tested and benchmarked on a made-up world of 2,500 nodes, 6,000 links, and 50 goods.
- **`#17`, first step (done):** Preparing the figures of a full-size snapshot took 227 s and now takes 0.20 to 0.35 s in a container (ADR-054). `crates/runner` holds it to 1 s with a full-size test in the `stability` stage.
- **`#41` (done):** Everyone lives on a job, a state office, the army, service, a plot, or property; countries that nobody plays set their taxes; any country can be played (ADR-055 to ADR-057). The `stability` stage holds the operator's targets for each country, 1836–1914, on 20 seeds.
- **`#45`, `#46` (done), before the map data of `#17`:** The map data says who lives in every place and which budget each country starts with, so the kinds of people and of taxes had to be settled first. The operator approved the rules and targets of both (ADR-058 to ADR-065).
- **`#47` (done):** Companies own buildings of one industry in several places, national carriers run canals, railways, and sea lanes, and both answer to taxes on profits, subsidies, charters, and a law on business (ADR-067 to ADR-070).
- **`#17`:** Expand to ~2,500 Earth nodes, ~6,000 links, ~50 historical goods, Suez/Panama canals, global powers, and worldwide frontiers, plus spatial indexing / zoom-level LOD / frustum culling in `crates/app` preserving `<= 8.3 ms` p95 frame work time.
- **`#18`:** Complete 1836–1914 Industry, Society, and Military/Naval tech trees, era production methods, and Aurora-style components with zero dead-end prerequisites or deflation spirals across 78-year / 20-seed campaigns.
- **`#19` (done; ADR-074 to ADR-078):** Multi-party diplomatic plays & crisis conferences, spheres of influence / customs unions, colonial partition agreements, debt/gunboat diplomacy, alliance cascades, and multi-theater Great-Power AI with inspectable `explain_*` scoring.
- **Categories of laws (at the operator's request, no issue yet):** Each category offers several variations with their own effects, similar to Victoria 3. The six kinds of today (trade, taxation, colonies, land, labor, business) are the start. Limits on taxes, poor relief, schools, and the note-issuing bank belong here; `#46` adds no laws.
- **`#61`, first part `#69` (done; ADR-082):** `F1` and `F3` share a table with one row for each group, and a sorted list keeps its order until the next snapshot. Construction, treaties, and `F9` keep their short lists.
- **`#61`, second part `#70` (done; ADR-083):** `F2` (on World), `F4`, `F5`, and `F6` open with one row for each group as well. `#71`, look and top bar, is left.
- **`#50` (at the operator's request):** Building list, technologies, budgets, companies, and the full map each shift the balance, so targets set before them are only provisional. Once they are in, compare each country with history and set new targets, for the operator to approve:
  - Employment: shares on the land, in industry, transport, building, service, and the state. Today the share on the land grows until 1914, while it fell in history.
  - Economies: people, output, prices, and trade between countries.
  - Budgets: treasuries, taxes, debt, and how much of all money they hold.
  - Starting debts: until then every country starts without debt, at the operator's request. Historical ones need sources, in years of revenue for each country.
  - Terms of work: when serfdom and slavery end where nobody plays, and what that does.
  - Sources for the historical numbers go into `docs/DECISIONS.md`; the targets of ADR-055 and ADR-058 were set by what the model can do, not by sources.
