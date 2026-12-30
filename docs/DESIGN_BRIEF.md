# Iron Ledger: Concept & Technical Design Brief (v3 — Full Grand Strategy Scope)

**Working title:** Iron Ledger  
**Era & Scope:** 1836–1914 grand strategy, economic, and naval/military simulation set on Earth (no space elements)  
**Target Platform:** macOS (Apple Silicon)  
**Vertical Slice Theater:** North Atlantic & Channel, 1836 (3 Great Powers + 1 Colonizable Frontier, ~12 nodes)

---

## Summary

**Iron Ledger** is *Victoria 3* rebuilt around *Aurora 4X*'s UI-first philosophy and granular physical bookkeeping. You run a 19th-century nation—managing populations, constructing buildings, researching technologies, negotiating treaties, colonizing frontiers, designing warships and military hardware from components, and expanding through conquest—all from a fast, tabular, inspector-driven native Mac console.

Three architectural decisions carry the design:

1. **Full grand strategy grounded in a physical freight graph.** Every city, port, or colonial outpost is a node with local markets, pops, and buildings linked by rail, canal, road, and sea lanes. Trade, treaties, colonial extraction, and military/naval supply all run on the same physical network.
2. **A fixed daily tick with staged cadences.** Freight, naval patrols, and front-line supply move daily; production, markets, and research settle weekly; politics, colonization, and budgets settle monthly. The simulation runs on its own thread and publishes an immutable snapshot via atomic swap, so the UI never waits on the simulation.
3. **Rust with `egui` on Metal.** One language, one native binary, virtualized tables, sub-second startup, and a strict compiler that catches agent mistakes early.

---

## 1. Core Fantasy & Grand Strategy Pillars

The fantasy is running a 19th-century Great Power from an ultra-legible command console: you construct industry, steer populations and politics, research steam and steel, design your own warship classes from hulls, boilers, armor, and guns, sign trade and defense treaties, claim colonial frontiers, and wage supply-driven wars of conquest—with every number explainable in one click.

### How the Pillars Connect

| Grand Strategy Pillar | Granular Subsystem | The Connection |
| --- | --- | --- |
| **Country & Construction** | **Node-level buildings & construction queues** | You construct and expand farms, mines, mills, shipyards, ports, and railways directly (or via state-chartered queues), consuming real Iron, Coal, Timber, and Machinery delivered to the site. |
| **Goods & Nodal Markets** | **Freight graph & automatic arbitrage** | Every node clears its own buy/sell orders weekly. Goods move automatically along links when `price_B - price_A > freight_cost + tariff`, up to link capacity. |
| **Production Methods** | **Capital equipment stocks & wear** | Upgrading a building's method requires shipping Machinery to that node. Active equipment wears monthly and demands spares; buffered upgrade equipment does not wear until activated. |
| **Pops, Needs & Politics** | **Local labor markets & interest groups** | Pops live at nodes, earn local wages, buy needs at local prices, migrate along links, and drive Interest Group clout and approval on inspectable numbers. |
| **Research & Tech Tree** | **Innovation points & technology unlocks** | Universities and clerks generate weekly research points allocated across Industry, Society, and Military/Naval trees—unlocking production methods, rail/ship components, laws, and colonial speed. |
| **Ship & Military Designer** | **Aurora-style component classes** | Design warship classes (hull, engine/boiler, armor, guns, coal bunkers) and army equipment patterns from unlocked components. Shipyards build hulls from real Iron/Machinery; fleets burn Coal and draw supply from coaling ports. |
| **Diplomacy & Treaties** | **Bilateral pacts & diplomatic plays** | Negotiate trade agreements (tariff cuts), transit/port access, defensive pacts, and alliances—or issue demands that escalate into war. Treaties directly alter tariffs, routes, and alliances. |
| **Warfare & Conquest** | **Supply-driven fronts & naval blockades** | Armies hold fronts and advance based on manpower, equipment quality, and freight supply; navies contest sea lanes and blockade enemy ports. Peace treaties transfer nodes (conquest), war reparations, or treaty ports. |
| **Colonization** | **Frontier claims & colonial administration** | Establish colonial outposts in uncolonized frontier nodes; growth scales with state bureaucracy, port/sea-lane supply, and medical/colonial tech, turning frontiers into resource-exporting nodes. |

### What Stays Abstracted (Anti-Busywork Guardrails)

To keep full grand-strategy depth fast and strategic rather than tedious:

* **No individual train/merchant-ship micro:** Freight moves automatically via arbitrage on link capacity pools; you set tariffs, link upgrades, and priority classes.
* **No tactical hex/real-time battle micro:** You design the ships/equipment, assign fleets to sea lanes/blockades and armies to fronts, and ensure supply; combat resolves deterministically from stats, readiness, and supply.
* **No 3D terrain or bloated character RPGs:** The map is a crisp schematic network with lenses; leaders are concise trait bundles.

---

## 2. UI-First Information Architecture & Lenses

The interface uses an **Aurora-inspired hybrid console**: a compact top bar sits above a **persistent schematic network map**, so spatial context (borders, fronts, sea lanes, colonies, and congested links) is never lost. Opening any management screen snaps a **docked split-pane** beside or below the map, and clicking any row, node, link, unit, or number opens a **collapsible right-hand Inspector drawer** that explains it.

### Principles

* **Persistent spatial context.** The schematic map stays visible as the live canvas. Clicking a congested rail line, a blockaded port, or a contested front in a table immediately highlights it on the map.
* **Dense tables without window sprawl.** Ledgers and designers open in a resizable docked split-pane rather than spawning overlapping OS windows.
* **Every number explains itself.** Clicking any highlighted numeric cell (or `Option+click` on any number) opens its derivation in the collapsible right-hand Inspector drawer, where every term is itself clickable.
* **One selection model.** Any entity (country, node, link, building, pop group, good, IG, tech, ship design, fleet/army, treaty, front) can be selected, pinned to the Watch List, cross-highlighted on the map, and navigated via `⌘[` / `⌘]`.
* **Single-window discipline.** Keep all views inside one native window (no multi-viewport OS windows on macOS Metal).

### Shell Layout & Top-Bar Indicators

* **Top bar:** Date & speed (`Space`, `1`–`5`, `⇧Space` run-to-interrupt), Treasury (cash & weekly net), Bureaucracy, Research (active tech & progress), Price Index, Standard of Living, Freight Load %, Military/Naval Readiness, and Unrest/Diplomatic alerts—plus one-click buttons for screens (`F1`–`F11`), Map Lens selector, and Watch List toggle.
* **Main canvas (persistent):** Schematic Network Map showing national borders/ownership colors, transport links, sea lanes, colonial frontiers, and active fronts/fleets.
* **Docked split-pane (toggleable):** Opens beside or below the map for active ledgers/designers (`M` collapses to full-screen map).
* **Right Inspector drawer (collapsible):** Entity details, clickable breakdown terms, 10-year sparkline, action buttons, and "used by / supplied by" links (`Esc` collapses).
* **Bottom strip:** Collapsible, filterable Event Log.

### Core Screens

| Key | Screen | Purpose |
| --- | --- | --- |
| `F1` | **Cabinet Overview** | National summary, active alerts, construction queue, and quick links to problems |
| `F2` | **Companies** | Companies and national freight carriers: places of business, cash, profit, tax, market share, charters |
| `M` | **Map Focus** | Collapses docked pane to full-screen map; Lenses: Political/Ownership, Price of Good X, Shortage, Freight Load, Standard of Living, Military Supply/Fronts |
| `F3` | **Markets** | Goods by node: price, vs base, supply, demand, stock, net flow, top supplier |
| `F4` | **Production & Construction** | Buildings by node, method switching, expansion/construction queue, equipment condition |
| `F5` | **Logistics** | Rail, canal, road, and sea links: capacity, load %, freight cost, transit days, upgrades, priorities |
| `F6` | **Population** | Pop groups by node: profession, size, wealth, SoL, wage, unemployment, IG split |
| `F7` | **Politics & Laws** | Interest groups (clout, approval terms, grievances) and national laws (tariffs, taxes, etc.) |
| `F8` | **Treasury** | Weekly/yearly revenue & expense ledger, tax rates, bond register |
| `F9` | **Designs & Forces** | **Aurora-style Ship/Equipment Designer** (components, tonnage, cost, coal burn, firepower) + Fleets, Armies, and Fronts |
| `F10` | **Diplomacy & Colonization** | Rival powers, relations, active Treaties (trade, alliance, peace/conquest), Diplomatic Plays, and Frontier Colonization progress |
| `F11` | **Research & Event Log** | Tech Tree (Industry, Society, Military/Naval) + full filterable Event Log |

---

## 3. Simulation & Performance Blueprint for macOS

### Tick Model & Cadences

Fixed 1-day tick on a dedicated simulation thread. Order inside every tick is strictly deterministic:  
`apply commands → daily → weekly (every 7th day) → monthly (1st of month) → yearly (1 Jan) → interrupt check → publish snapshot`.

| Cadence | Systems |
| --- | --- |
| **Daily** | Advance freight shipments; update link/berth loads; move fleets/armies & resolve front-line skirmishes/blockades; advance construction/shipbuilding; check interrupts. |
| **Weekly** | Physical production → Market clearing & price updates → Cash settlement → Freight arbitrage & congestion pricing → Pop needs & wealth → Research point accrual → Weekly treasury ledger. |
| **Monthly** | Local wage adjustment; inter-node migration; births/deaths; IG clout & approval; active equipment wear; colonization growth; AI country decisions (diplomacy, construction, war); bond coupons. |
| **Yearly** | Regional harvest index (seeded RNG); history compaction. |

### State & Threading Architecture

* **Definitions vs. State:** Static definitions (`goods`, `buildings`, `methods`, `techs`, `components`, `link_modes`, `professions`, `interest_groups`, `scenario`) live in `data/*.ron` and are loaded once.
* **Struct-of-Arrays with typed IDs:** Dense `Vec`s indexed by newtypes: `CountryId(u16)`, `NodeId(u32)`, `LinkId(u32)`, `GoodId(u16)`, `BuildingId(u32)`, `PopId(u32)`, `IgId(u8)`, `TechId(u16)`, `DesignId(u32)`, `FormationId(u32)`, `TreatyId(u32)`, `FrontId(u32)`.
* **Determinism:** Single seeded `ChaCha8Rng`, fixed iteration order, no `HashMap`/`HashSet` iteration in `sim`, `f64` math on one thread, `blake3` state hash.
* **Commands in, Snapshots out:** UI sends `Command` values over `crossbeam-channel`; sim publishes `Arc<Snapshot>` via `arc-swap` (at most once per UI frame at speed 5). `history: Arc<History>` is only rebuilt/swapped on weekly ticks.
* **Pure `explain_*` functions:** Every derived figure is computed by a pure function accepting `out: Option<&mut Vec<Term>>`.

### Tech Stack (Pinned Workspace)

* **Language:** Rust (stable), targeting `aarch64-apple-darwin`
* **UI:** `eframe`, `egui`, `egui_extras` (`TableBuilder::rows`), `egui_plot` — **all four pinned to the exact same minor release in workspace `Cargo.toml` during M0**
* **Data & Threading:** `serde`, `ron`, `postcard`, `crossbeam-channel`, `arc-swap`, `rand`, `rand_chacha`, `blake3`, `anyhow`, `thiserror`
* **Profiling & Testing:** `criterion`, `puffin`, `puffin_egui`

---

## 4. Agent Handoff Spec: Phased Vertical Slice ("North Atlantic & Channel 1836")

To ensure the game is playable early and never collapses under scope, we use a **compact multi-country theater (~12 nodes)** so every grand strategy system (country control, treaties, research, ship design, conquest, colonization) is built into the data model from M1, and delivered in clean, testable milestones.

### Ground Rules
* Rust stable, single Cargo workspace (`defs`, `sim`, `runner`, `app`, `cli`). Dependency rule: `app -> runner -> sim -> defs` and `cli -> sim -> defs`.
* Lock a single compatible `egui` family version during M0.
* Gate before finishing any milestone or handoff: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` must all pass.
* Maintain `STATE.md` and `DECISIONS.md`. All balance numbers live in `data/*.ron`.
* `sim` never depends on `egui`; `app` never mutates `sim` state directly.

### Scenario: North Atlantic & Channel 1836 (~12 Nodes)
* **Britain (Player default):** London (capital, port, shipyard), Manchester (mills, machine works), Liverpool (port), Wigan (coal, ironworks).
* **France (AI / playable):** Paris (capital, workshops), Le Havre (port, shipyard), Lille (coal, mills).
* **Prussia (AI / playable):** Berlin (capital, ironworks), Hamburg (port, shipyard), Ruhr (coal, machinery).
* **Uncolonized Frontier (2 nodes):** West African Coast (timber/rubber/palm oil potential, colonizable via sea lane from Atlantic ports), Cape Outpost (strategic coaling station).
* **Goods (10):** Grain, Coal, Timber, Raw Cotton, Cloth, Clothing, Iron, Machinery, Arms/Munitions, Fine Goods.

### Core Simulation Math (Locked Fixes)
1. **Physical Production:** `output = level * base_output * throughput(level) * staffing * input_fill * equipment_factor`.
2. **Market Clearing:** `ratio = (demand - supply) / max(demand, supply, 0.001)` (bounded `[-1, 1]`); `target = base * (1.0 + 0.75 * ratio)`; `price += 0.5 * (target - price)`. Priority fill: pop basic needs → military/naval supply → building inputs → construction/equipment orders → pop luxuries.
3. **Cash Settlement:** Buildings settle revenue/inputs at the **newly cleared weekly prices**, pay wages, and distribute profit.
4. **Equipment & Wear:** Active equipment wears at 2%/month; **buffered equipment for a pending method upgrade does not wear until activated.**
5. **Freight & Congestion:** Each week, one deterministic search per good from all its sellers finds the cheapest supply for every market, on routes of any length; the most profitable trade books first (ADR-053). Links above 90% load apply congestion surcharge `cost * (1.0 + 2.0 * (load - 0.9) / 0.1)`. Enemy naval blockades cut sea-lane capacity.

### Milestones (Staged Delivery)
* **M0 (Shell & Runner):** Workspace, pinned `egui`, single-window shell (top bar + persistent map canvas), `runner` thread, F12 CPU/GPU frame-work-time overlay (`<= 8.3 ms` target).
* **M1 (Defs & Multi-Country Scenario):** `defs` crate with `CountryId`, `TechId`, `DesignId`, `TreatyId`, `FrontId`; `data/*.ron` for North Atlantic & Channel 1836; `cli` deterministic `blake3` hash.
* **M2 (Economy, Construction & Pops):** Production, market clearing, cash settlement, pops, building construction/expansion queues, method switching + equipment orders.
* **M3 (Freight & Trade):** Inter-node arbitrage, rail/canal/sea links, tariffs, congestion, link upgrades.
* **M4 (Docked Ledgers & Inspector):** Virtualized split-pane tables (`F3`–`F6`, `F8`), collapsible Inspector drawer, clickable `explain_*` breakdowns.
* **M5 (Persistent Map, Lenses & UX):** Schematic map with national borders/ownership, 6 lenses, map-to-table cross-highlighting, `⌘K` command palette, `⌘[`/`⌘]` history.
* **M6 (Politics, Research & Colonization):** Interest groups, laws (tariffs/taxes), Tech Tree (`F11`) unlocking methods & components, and Frontier Colonization mechanics.
* **M7 (Aurora-Style Ship/Military Designer):** `F9` Component Designer (hull, boiler, armor, guns, coal burn), Shipyard production queue, Fleet & Army formations drawing Coal/Arms from the freight graph.
* **M8 (Diplomacy, Treaties & Conquest):** `F10` Diplomacy (Trade Pacts, Alliances, War Declarations), Front-line warfare & naval blockades, Peace Treaties transferring node ownership (conquest), basic AI country behavior.
* **M9 (Balance, Stress & QA):** `criterion` benchmarks, `--stress` 500-row table test, 50-year/20-seed no-NaN stability test, README.

### Acceptance Criteria (Key Gates)
1. Cold start `< 1s`; at speed 5, **CPU/GPU frame work time** `<= 8.3 ms` at 95th percentile (independent of external monitor vsync).
2. `cli --years 10 --seed 42` finishes in `< 2s` with a reproducible `blake3` hash; command-log replay matches the hash.
3. Every numeric cell opens a clickable breakdown reproducing the displayed value within `0.01`.
4. **Economic & Political causality:** Raising grain tariff raises domestic grain price, lowers Workingmen's real wage, and shifts IG approvals (test).
5. **Research & Equipment:** Researching Steam Turbines or Power Looms unlocks the component/method; building a ship or upgrading a mill consumes real Iron/Machinery via freight (test).
6. **Diplomacy, Colonization & Conquest:** Signing a trade treaty lowers bilateral tariffs; colonizing a frontier transfers it to player control; winning a war transfers a contested node's ownership and re-routes its freight/markets (integration tests).
7. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` all pass.

---

## 5. Delegation Plan: Google Antigravity vs. Claude Code

| Phase / Milestone | Owner | Scope |
| --- | --- | --- |
| **Phase 0: Governance & Scaffold** | **Antigravity** | Repo init, workspace `Cargo.toml` (pinned versions), `AGENTS.md`, `CLAUDE.md`, `STATE.md`, `DECISIONS.md`, milestone briefs. |
| **M0: Shell & Runner** | **Claude Code** | `eframe` top-bar + persistent map shell, `runner` thread, `crossbeam-channel` + `arc-swap`, F12 frame-work-time overlay. |
| **M1: `defs` & Scenario Data** | **Split** | **Claude Code:** `defs` schema & `cli` hash harness.<br>**Antigravity:** Author `data/*.ron` (Britain, France, Prussia, Frontiers, Techs, Ship Components). |
| **M2–M3: Economy, Construction & Freight** | **Claude Code** | Production, markets, construction queues, pops, freight graph, `explain_*`, determinism tests. |
| **M4: Docked Ledgers & Inspector** | **Claude Code** | Virtualized split-pane tables, collapsible Inspector drawer, clickable `Vec<Term>` breakdowns. |
| **M5: Map, Lenses & UX Polish** | **Antigravity** | Persistent schematic map (borders, links, fronts, colonies), lenses, cross-highlighting, `⌘K` palette, 4K readability polish. |
| **M6: Politics, Research & Colonization** | **Claude Code** | IGs, laws, Tech Tree unlocks, frontier colonization growth & tests. |
| **M7: Ship/Military Designer (`F9`)** | **Split** | **Claude Code:** Component math, shipyard build queues, fleet/army supply draw.<br>**Antigravity:** `F9` Aurora-style designer UI layout & component balance in `data/*.ron`. |
| **M8: Diplomacy, Treaties & Conquest** | **Claude Code** | Treaties, war/front resolution, naval blockades, peace-treaty node transfer, basic AI loop, integration tests. |
| **M9: Balance, Stress & QA** | **Split** | **Antigravity:** Balance tuning via `cli`, manual UX checks, README.<br>**Claude Code:** `criterion` benches, `--stress` 500-row test, 50-year/20-seed no-NaN test. |

### Three Handoff Rules
1. **Strict crate locks:** Never run both agents on the same crate simultaneously. Work sequentially by milestone, or restrict Antigravity to `data/*.ron` and docs while Claude Code works in `crates/sim`.
2. **Update `STATE.md` + `DECISIONS.md`:** Before switching tools, the outgoing agent updates `STATE.md` and appends any spec clarifications to `DECISIONS.md`.
3. **Mandatory green gate:** No handoff occurs until `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` all pass.