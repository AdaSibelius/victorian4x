# DECISIONS (Architectural Decision Records)

Core architectural and spec judgment calls for **Iron Ledger**, grounded in `docs/DESIGN_BRIEF.md` (v3), `docs/DESIGN_INTENT.md` (`D1`–`D7`), and `ARCHITECTURE.md`. Append new entries whenever a spec or architecture judgment call is made; mark superseded decisions rather than deleting them.

Do not read this file whole. These commands are its index, and stay current as entries are added:

```bash
# Every ADR with its status
grep -E '^(## ADR|- \*\*Status)' docs/DECISIONS.md
# Which ADRs mention a topic
awk -v t='snapshot' '/^## ADR/{h=$0} h && index(tolower($0), t) {print h; h=""}' docs/DECISIONS.md
# One ADR in full
awk '/^## ADR/{on=/ADR-054:/} on' docs/DECISIONS.md
# What later ADRs changed about it: its own status line may not say
grep -oE '.{0,80}ADR-024.{0,80}' docs/DECISIONS.md
```

## ADR-001: Rust Stable + Pinned `egui` Family Single-Window macOS Metal Shell
- **Status:** Accepted
- **Context:** Iron Ledger needs dense, virtualized tabular consoles, sub-second cold start, `<= 8.3 ms` p95 frame work time on Apple Silicon macOS, and strict compile-time safety across multi-agent edits.
- **Decision:** Build as one native Rust binary using `eframe`, `egui`, `egui_extras` (`TableBuilder::rows`), and `egui_plot` — all four pinned to the **exact same minor release** during M0 (`#1`). Use a single native window with docked split-panes rather than multi-viewport OS windows (`D3`).
- **Consequences:** Eliminates macOS Metal multi-viewport glitches and keeps spatial map context always visible; requires strict version coordination when upgrading `egui`.

## ADR-002: Five-Crate Workspace & Inward Dependency Boundaries
- **Status:** Accepted
- **Context:** Multi-agent development and headless testing require strict separation between contracts, simulation logic, threading, UI, and CLI tooling.
- **Decision:** Partition into `crates/defs`, `crates/sim`, `crates/runner`, `crates/app`, and `crates/cli`. Allowed dependencies: `app -> runner -> sim -> defs` and `cli -> sim -> defs`. `crates/sim` never imports UI, I/O, clock, threads, or unseeded RNG (enforced by `scripts/gate.json`).
- **Consequences:** Fast headless simulation and clean crate-lock boundaries between agents; UI can never mutate `sim::World` directly.

## ADR-003: Fixed Daily Tick on Dedicated Thread (`crossbeam-channel` + `arc-swap`)
- **Status:** Accepted
- **Context:** High-speed simulation (speed 5) must never stall UI rendering or input responsiveness.
- **Decision:** Run a fixed 1-day tick inside `crates/runner` with deterministic internal cadence order: `apply commands -> daily -> weekly (every 7th day) -> monthly (1st of month) -> yearly (1 Jan) -> interrupt check -> publish snapshot`. UI sends `Command` values over `crossbeam-channel`; runner publishes immutable `Arc<Snapshot>` via `arc-swap` (at most once per UI frame at speed 5). `history: Arc<History>` swaps only on weekly ticks.
- **Consequences:** Lock-free rendering at native frame rates and clean separation of simulation cadences; snapshots must be compact and projection-ready.

## ADR-004: Strict Determinism, SoA Typed IDs & Versioned Persistence
- **Status:** Accepted
- **Context:** Bugs must reproduce, balance comparisons require repeatable runs, and saves/replays must never diverge across runs or platforms.
- **Decision:** Store simulation state as Structure-of-Arrays (SoA) dense `Vec`s indexed by typed newtypes (`CountryId(u16)`, `NodeId(u32)`, `LinkId(u32)`, `GoodId(u16)`, `BuildingId(u32)`, `PopId(u32)`, `IgId(u8)`, `TechId(u16)`, `DesignId(u32)`, `FormationId(u32)`, `TreatyId(u32)`, `FrontId(u32)`). Use a single seeded `ChaCha8Rng`, `f64` math on one thread, **no `HashMap` or `HashSet` in `crates/sim`**, `blake3` canonical state hashing, and versioned `postcard` binary saves plus command-log replay.
- **Consequences:** Exact replayability across headless CLI and live runs; schema changes require version bumps, migrations, and immutable fixtures.

## ADR-005: Pure `explain_*` Derivation Functions
- **Status:** Accepted
- **Context:** Pillar `D4` mandates that every derived number explains itself in one click with zero opaque modifiers.
- **Decision:** Every derived economic, political, military, or diplomatic figure is computed by a pure function accepting `out: Option<&mut Vec<Term>>`. Displayed numeric cells must match their Inspector derivation sum within `0.01`.
- **Consequences:** Single source of truth for simulation math and UI explanations; prevents formula drift between ledger display and simulation rules.

## ADR-006: Unified Physical Freight Graph & Locked Vertical-Slice Simulation Math
- **Status:** Accepted; the price target follows the price level of ADR-063 instead of the base price, and leaves out the usual reserve of ADR-088
- **Context:** Pillar `D2` requires trade, colonial extraction, and military/naval supply to run on one physical network with consistent, inspectable equations.
- **Decision:** Lock these core vertical-slice equations (`docs/DESIGN_BRIEF.md` section 4):
  1. **Production:** `output = level * base_output * throughput(level) * staffing * input_fill * equipment_factor`.
  2. **Market clearing:** `ratio = (demand - supply) / max(demand, supply, 0.001)` bounded `[-1, 1]`; `target = base * (1.0 + 0.75 * ratio)`; `price += 0.5 * (target - price)`. Priority fill: pop basic needs -> military/naval supply -> building inputs -> construction/equipment orders -> pop luxuries.
  3. **Cash settlement:** Revenue/inputs settle at **newly cleared weekly prices**, then wages and profit distribute.
  4. **Equipment wear:** Active equipment wears at `2%/month`; buffered equipment for a pending method upgrade does **not** wear until activated.
  5. **Congestion & blockades:** Links above `90%` load apply surcharge `cost * (1.0 + 2.0 * (load - 0.9) / 0.1)`. Enemy naval blockades cut sea-lane capacity.
- **Consequences:** Prevents double-counting, stale-price profit distortions, and premature upgrade spoilage; all formulas are directly unit-testable.

## ADR-007: Slice-Only Floyd-Warshall Freight Routing (`SLICE-ONLY`)
- **Status:** Superseded by ADR-053 (`#16`)
- **Context:** The Phase 1 vertical slice has ~12 nodes (`<= 50`), where simplicity and determinism matter more than asymptotic graph speed.
- **Decision:** Use Floyd-Warshall on cost/ton (max 3 hops) tagged `// SLICE-ONLY: Floyd-Warshall on cost/ton (max 3 hops) for <= 50 nodes` throughout Phase 1. Replace it with scalable deterministic routing in Phase 2 Epic `#16` before scaling to ~2,500 nodes / ~6,000 links.
- **Consequences:** Delivers M3 freight arbitrage quickly and deterministically while clearly bounding technical debt with a tracked epic.

## ADR-008: Aurora-Inspired Hybrid Console UI (`F1`–`F11`) & Mutable Audio Cues
- **Status:** Accepted; amended by ADR-070 (`F2` is Companies, `M` is Map Focus)
- **Context:** Pillar `D3` and `D7` specify high analytical density without OS window sprawl or intrusive audio.
- **Decision:** Persistent schematic network map sits beneath a compact top bar; ledgers/designers (`F1`, `F3`–`F11`) open inside a toggleable docked split-pane (`F2` collapses to full-screen map); right-hand Inspector drawer collapses with `Esc`; bottom Event Log strip is collapsible and filterable; `⌘K` palette and `⌘[`/`⌘]` history navigate a single unified `Selection` model. Audio cues for key alerts/interrupts are unobtrusive and mutable (`D7`).
- **Consequences:** Preserves border/front/sea-lane spatial context while editing tables or designing warships.

## ADR-009: Data-Driven Balance (`data/*.ron`), Slice Theater & Anti-Busywork Guardrails
- **Status:** Accepted
- **Context:** Balance iteration must not require recompiling simulation logic, and grand strategy depth must avoid tedious micro (`D1`, `D5`, `D6`).
- **Decision:** Keep all static definitions and balance numbers in `data/*.ron` validated once at the `crates/defs` edge. Build Phase 1 around the North Atlantic & Channel 1836 theater (Britain, France, Prussia + West African Coast & Cape Outpost; 12 nodes, 10 goods). Abstract out individual trains/merchant ships, tactical hex/real-time battles, 3D terrain, and bloated character RPGs.
- **Consequences:** Fast `.ron`-only balance tuning (accessible to Gemini/Antigravity while Claude works in Rust crates) and crisp strategic pacing.

## ADR-010: Multi-Agent Governance, Strict Crate Locks & `docs/` Canonical Paths
- **Status:** Accepted; amended by ADR-084 (`build` dropped; `--perf` tier and per-stage input hashing added)
- **Context:** The Phase 0 task prompt referenced `iron_ledger_design_brief_v2.md` and root-level governance docs, whereas the initialized repository contains the evolved v3 brief at `docs/DESIGN_BRIEF.md` and enforces doc paths/budgets under `docs/` via `scripts/gate.json` and `scripts/verify.py`.
- **Decision:** Treat `docs/DESIGN_BRIEF.md` (v3) as the single source of truth superseding `iron_ledger_design_brief_v2.md`. Maintain a single set of governance docs aligned with `scripts/gate.json`: root `AGENTS.md` and `CLAUDE.md` (combined `<= 200` lines), `ARCHITECTURE.md` (`<= 150` lines), `docs/STATE.md` (`<= 60` lines), `docs/ROADMAP.md`, `docs/DECISIONS.md`, and `docs/DESIGN_INTENT.md`. Enforce strict per-issue crate locks, mandatory full gate (`fmt`, `clippy -D warnings`, `test`, `build`), and the 4-item Next-Step Handoff Block (`AGENTS.md` section 11).
- **Consequences:** Zero duplicate/drifting governance files, full compatibility with `scripts/verify.py` and `stop_verify.py`, and unambiguous multi-agent handoffs.

## ADR-011: `egui` 0.33 Family Pins (`egui_plot` Numbered One Minor Ahead)
- **Status:** Accepted (`#1`); clarifies the "exact same minor release" wording of ADR-001
- **Context:** `egui_plot` left the egui repository, and since 0.32 its version runs one minor ahead of the egui it is built on. `puffin_egui` lags behind egui: its newest release (0.30) needs egui 0.33. The last release where all four crates carry the same number and `puffin_egui` also fits is egui 0.28 (mid-2024).
- **Decision:** Read "same minor" as "one egui version in the build". Pin `eframe`, `egui`, `egui-wgpu`, and `egui_extras` to `=0.33.3`, `egui_plot` to `=0.34.1` (built on egui 0.33), `puffin` to `=0.20.0`, and `puffin_egui` to `=0.30.0`. `egui-wgpu` is a direct dependency because its default features select the Metal backend; eframe's `wgpu` feature selects none and the app then fails at launch.
- **Consequences:** `cargo tree -d` must never list `egui` twice. Moving past egui 0.33 waits for a matching `puffin_egui`, or for dropping it. Identical version numbers would mean egui 0.28, whose wgpu cannot report when a frame's GPU work completed (needed by ADR-013).

## ADR-012: Pacing Belongs to the Runner, Not the Simulation
- **Status:** Accepted (`#1`); amended by ADR-024 (one channel also carries world commands) and ADR-048 (urgent events pause at every speed)
- **Context:** The brief names speeds 1–5 and run-to-interrupt but gives no rates and no list of interrupts.
- **Decision:**
  1. `SetSpeed`, `TogglePause`, and `StepDay` choose *when* a day is ticked, never what it does. `crates/runner` consumes them; `sim::World` does not know its speed. They stay out of the command-log replay, which only needs commands that change the world.
  2. Speeds 1–5 run at 1, 3, 10, 30, and 240 days per second. Run-to-interrupt is unpaced. A stall is dropped rather than replayed as a burst.
  3. An interrupt ends only run-to-interrupt; numbered speeds keep going and the event is logged. The one interrupt so far is New Year.
  4. `Space` resumes the last numbered speed, never run-to-interrupt.
  5. At speed 5 and run-to-interrupt, a snapshot is published only after the UI has read the previous one. That is what bounds publishing to once per UI frame at any refresh rate.
- **Consequences:** Replays do not depend on wall-clock speed. An unread snapshot must always have an `on_publish` wake-up behind it, or a fast run would wait for a UI that sleeps.

## ADR-013: Frame Work Time Measurement (`F12`)
- **Status:** Accepted (`#1`)
- **Context:** The `<= 8.3 ms` target excludes vsync. eframe owns the render pass, and Apple GPUs cannot write timestamps inside a pass.
- **Decision:** CPU time is eframe's `cpu_usage` (update plus render, without vsync waits). GPU time runs from the end of pass encoding until the GPU reports the frame complete, polled every 0.1 ms on a separate thread. Both show a nearest-rank p95 over the last 240 frames, and each must meet the target. Measurement runs only while the overlay is open, which also forces continuous repainting.
- **Consequences:** GPU readings include submit overhead and so err on the slow side. Judge the target only on `--release` builds.

## ADR-014: Definition Files, Keys & Typed IDs
- **Status:** Accepted (`#2`); item 1 amended by ADR-017
- **Context:** The brief names the definition files and twelve runtime IDs, but no field lists, no reference format, and no IDs for building types, methods, components, link modes, or professions.
- **Decision:**
  1. A data directory holds nine files: `goods`, `buildings`, `methods`, `techs`, `components`, `link_modes`, `professions`, `interest_groups`, and `scenario` (`.ron`). All are required, and unknown fields are errors.
  2. Definitions refer to each other by a string `key` (lowercase letters, digits, `_`). `load_defs` replaces keys with IDs numbered in file order, and stops at the first problem with a typed `DefsError` naming file, entry, and field.
  3. One generic type serves the file and the loaded form (`MethodDef<String, ..>` and `MethodDef`), so the two cannot drift.
  4. Added IDs: `BuildingTypeId(u16)`, `MethodId(u16)`, `ComponentId(u16)`, `LinkModeId(u8)`, `ProfessionId(u8)`. `BuildingId` stays the building standing at a node.
  5. Schemas carry only what the brief or an issue names. Laws, starting stocks, wealth, and wages arrive with the milestone that uses them. Unlocks are written on the unlocked thing (`unlocked_by`), never on the tech.
  6. The first country in `scenario.ron` is the default player. A node is either `control: Country("key")` or `control: Frontier`.
- **Consequences:** `crates/defs/tests/fixtures/valid/` is a complete example for authors of `data/`. Adding a schema field changes the save format (ADR-015).

## ADR-015: World Commands, Saves & Command Logs
- **Status:** Accepted (`#2`)
- **Context:** ADR-004 asks for versioned saves and replay, ADR-012 keeps pacing out of the log, and invariant I4 wants old saves to load even after `data/` is rebalanced.
- **Decision:**
  1. World-changing commands are their own type, `WorldCommand`. The log stores only that type. The first one is `SetResearch`; it records the choice, and `#8` adds progress.
  2. `World::submit` checks a command at once and returns a typed rejection. Accepted commands apply at the start of the next tick, and the state keeps all of them, so any world can produce its complete log.
  3. The date advances first, then ADR-003's stages run. Weekly means `days_elapsed` divisible by 7.
  4. The state hash is `blake3` over the `postcard` encoding of `State`. The definitions have their own hash.
  5. Both file kinds are framed as magic, format version, `blake3` checksum, payload.
  6. A save embeds its definitions: a running campaign keeps the balance it started with. A command log stores the definitions' hash and the final state hash; replay refuses other definitions and reports a different end state as an error.
- **Consequences:** Rebalancing `data/` never breaks a save, but also never reaches one. Any change to `State` or `Defs` needs a save version, a migration, and a fixture. Command logs stay readable, but replay only on the definitions and rules they were recorded with.

## ADR-016: M1b Scenario Data Conventions (1836 North Atlantic & Channel)
- **Status:** Accepted (`#3`)
- **Context:** `docs/DESIGN_BRIEF.md` section 4 specifies the 10 goods, 12 nodes, and 3 great powers plus 2 frontiers, while leaving exact starting tech sets, non-commodity building outputs, and link layouts to `data/*.ron`.
- **Decision:**
  1. `shipyard`, `port`, and `university` methods use `outputs: []` until M6/M7 wire research points, port capacity/coaling, and shipyard hull queues, rather than emitting placeholder goods.
  2. Britain starts with `puddling`, `steam_engine`, `locomotives`, `power_looms`, and `joint_stock_companies` so the 1830 Liverpool–Manchester Railway and Manchester power-loom mills are active in 1836. France starts with `puddling`, `steam_engine`, `joint_stock_companies`, and `percussion_caps`; Prussia starts with `puddling`, `percussion_caps`, `joint_stock_companies`, and `central_statistics`.
  3. Keep `steam_turbines` in the starter tech tree (unlocking the `steam_turbine` engine component) to match the `docs/DESIGN_BRIEF.md` section 4 acceptance criterion.
  4. Use key `arms_munitions` (display name `Arms & Munitions`) for the brief's `Arms/Munitions` good.
- **Consequences:** Zero fake commodity supply from non-commodity buildings; all 12 nodes are connected with all 4 link modes (`road`, `rail`, `canal`, `sea_lane`) and ready for M2/M3 without changing `data/` keys.

## ADR-017: Economy Numbers Live in `economy.ron`, Built In Until a Data Directory Brings Its Own
- **Status:** Accepted (`#4`); amends ADR-014 item 1 (nine required files)
- **Context:** The economy needs numbers the nine files have no place for (tax, wear, savings, birth rates). ADR-009 wants them in data, but `data/` was outside the crate lock of `#4`.
- **Decision:** `economy.ron` is a tenth, optional file. Without it, `load_defs` uses `crates/defs/src/content/economy.ron`, compiled in. A file that exists but is broken is an error, never replaced by the built-in one. Version 1 saves get the built-in numbers too. The three numbers locked by ADR-006 (0.75, 0.5, 2%) are in the file with a comment saying so.
- **Consequences:** Rebalancing needs no recompile: copy the file into `data/` and edit it. Once it is there, make it required and delete the optional path.

## ADR-018: Who Owns Goods and Money
- **Status:** Accepted (`#4`); item 2 amended by ADR-063 (banks create notes), and the credit of item 3 replaced by bonds in ADR-062
- **Context:** ADR-006 gives the price formula and the order of settlement, but not who holds unsold goods, what a shortage of cash does, or who pays for buildings without a product.
- **Decision:**
  1. Goods belong to buildings: `inputs`, unsold `outputs`, installed `equipment`, and an upgrade `buffer`. Market supply is everything in local output stores, and all sellers sell the same share. Buildings lay off staff as their store fills, instead of being paid for goods nobody bought.
  2. Money is only ever moved. Treasuries, building cash, and pop wealth add up to the same total forever.
  3. Buyers order what they can pay at last week's price; that demand sets the new price. Orders are then cut to what the buyer can pay at the new price, and only then rationed by priority. Pops and buildings cannot go into debt. States stop at `credit_limit`.
  4. A building hires no more staff than it can pay at the end of the week. It buys equipment only with cash beyond one more week of running costs.
  5. Cash above working capital is paid out as dividends to `owners` pops: at the node, else in the country, else to everyone at the node.
  6. A building whose method has no output (port, shipyard, university) is public: the state pays its staff, inputs, and equipment. On a frontier nobody does, and it stands idle.
- **Consequences:** Two conservation tests guard every later system. Freight (`#5`) must move goods between owners and pay for them, not create a pool of its own.

## ADR-019: Construction and Method Switches
- **Status:** Accepted (`#4`); working capital no longer exceeds what the treasury holds (ADR-062)
- **Decision:**
  1. `Build` queues one level at a node the country owns. The first project of a queue orders its materials and the equipment for its method, paid by the state. A day of work needs its share of every good on site.
  2. A finished private level receives working capital from the treasury, even beyond the credit limit, since a building without cash could never open.
  3. `SetMethod` fills the buffer. The switch happens after the weekly market that completes it, for all levels at once, and the old equipment is scrapped. Naming the current method calls the switch off; the goods stay as unworn spares.
  4. An expansion of a building that switched methods in the meantime delivers its equipment as spares.
- **Consequences:** A project whose goods never arrive blocks the queue behind it. ADR-025 lets the player move or cancel it.

## ADR-020: Pops, Wages, Harvest, and Command Logs of Older Rules
- **Status:** Accepted (`#4`); item 1 amended by ADR-088, item 4 superseded by ADR-055
- **Decision:**
  1. The reference wage buys all needs of a pop once at base prices when its whole workforce has a job. Wages move toward `reference * (1 + 0.5 * scarcity)`, where scarcity compares jobs with workers the way prices compare demand with supply.
  2. Standard of living runs from 0 to 20: ten points for basic needs met and ten for luxuries bought, each weighted by cost at base prices.
  3. Each month pops move along a link to the neighboring node with the best life for their profession, within their country only. Migration abroad waits for laws and treaties.
  4. Pops do not change profession yet, so a node cannot staff a method whose professions nobody nearby has.
  5. The harvest scales `base_output` of the goods listed as `crops`, one draw per node on 1 January. The first year is normal.
  6. A version 1 command log can be read, but its replay is refused, as ADR-015 foresaw: the rules it was recorded with are gone.
- **Consequences:** Real wages react to local prices, because the reference wage does not follow them. `#8` needs this for its tariff test.

## ADR-021: Who Trades, and What a Trade Costs
- **Status:** Accepted (`#5`); free transit in item 5 superseded by ADR-038
- **Context:** ADR-006 lets goods move when `price_B - price_A > freight_cost + tariff`. ADR-018 requires that goods and money move between owners. Nobody in the simulation is a merchant.
- **Decision:**
  1. A shipment stays the property of the buildings that made its goods. At the destination it waits in a depot, counts as supply there, and pays its makers the local price once a buyer takes it.
  2. The makers pay freight and tariff on departure, from their cash. A building that cannot pay sends less.
  3. Freight goes to the pops at both ends of each link, by size, and is taxed as income. A link with nobody at either end carries nothing.
  4. A trade is limited to the supply at which the ADR-006 price formula targets the landed cost, and to `stock_weeks` of demand. Goods already on their way and markets held before the arrival are counted. The origin keeps what its own buyers will need next week. Volume therefore falls smoothly as a tariff rises, instead of stopping at a threshold.
  5. A tariff is a share of the price at the origin, set by importer, partner, and good. The importer's treasury receives it. Every rate starts at `starting_tariff` (10%). Frontiers neither charge nor pay, and transit through a third country is free.
  6. Trade is settled once a week, after wages and before dividends. Shipments move daily.
- **Consequences:** A maker carries the risk that the price falls while its goods travel. Letting owner pops advance the charges was tried and dropped: over 20 seeds it neither raised living standards nor saved firms. Treaties (`#8`) change tariffs through `countries.tariffs`.

## ADR-022: Capacity, Congestion, and Ports
- **Status:** Accepted (`#5`)
- **Decision:**
  1. The tons entering a link in any seven days in a row never exceed its capacity. Load is the last seven days' tons over capacity. Later legs of a route are booked for the day the cargo gets there.
  2. Links fill to 90% first and then in four equal steps. A booking pays the ADR-006 surcharge at the load it leads to, and between steps traffic may turn to a cheaper route.
  3. A sea lane needs a port at both ends. `freight.berths` in `economy.ron` gives the tons a week per level; changing ships uses a port twice. Levels count, not staff: a port short of timber could otherwise never receive any.
  4. `SetLinkPriority` lets `Necessities` or `Materials` book a link before everything else. The default is profit per ton. The military class of design brief section 4 follows with formations in `#10`.
  5. `UpgradeLink` queues a level in the construction queue of a node at one end, with `upgrade_cost` delivered by the market there and `link_upgrade_days` of work. A port is expanded with `Build`.
  6. `links.open` multiplies the capacity of a sea lane. Blockades (`#12`) will set it; until then it is 1.
- **Consequences:** ADR-019 now also covers links.

## ADR-023: Save Version 3
- **Status:** Accepted (`#5`)
- **Decision:** Version 3 adds shipments, depots, link and berth traffic, tariffs, priorities, and link projects. Version 1 and 2 saves load with nothing on its way, the tariffs of a new campaign, and the built-in freight rules. The command log format stays at version 1: new commands were appended, and a log is refused on other definitions (ADR-015).
- **Consequences:** `save_v3.bin` joins the fixtures that must never be regenerated.

## ADR-024: Every Displayed Number Is a `Measure` With Its `Figure`
- **Status:** Accepted (`#6`); amends ADR-012 item 1; item 3 amended by ADR-071
- **Context:** ADR-005 wants each number to explain itself, but `explain_*` functions need the world, which belongs to the simulation thread. The UI has only snapshots.
- **Decision:**
  1. `Measure` names every number the UI can show. A `Snapshot` maps each to a `Figure`: its value and its terms. Tables and the Inspector name a measure and never bring a value of their own, so a number without a derivation cannot be shown.
  2. `crates/runner` projects snapshots, not `crates/sim`, because only the UI needs them. A snapshot of the slice has about 1,500 figures and takes 0.4 ms. For the full map (`#17`) the figures should follow what is on screen.
  3. A week joins the history on its last day, when its ledgers are complete. The history covers 522 weeks, belongs to the runner, and is not saved: a loaded campaign starts a new one. "52 weeks" sums what is recorded, this week included.
  4. Tables round for reading. The Inspector shows two decimals, and the tolerance of 0.01 applies to unrounded values.
  5. `Command::World` carries a `WorldCommand` to the runner, which submits it and reports a refusal in the next snapshot. Pacing still never reaches the log.
  6. `Selection` covers what exists: countries, nodes, markets, goods, buildings, projects, links, pops, interest groups, and techs. Ship designs, formations, treaties, and fronts join with their milestones.
  7. If the simulation thread panics, it sets a flag and wakes the UI once more.
- **Consequences:** A new number needs a `Measure`, an `explain_*`, and a line in the projection; the compiler then asks for its name and unit. Terms of the last week need facts that nobody kept before, hence save version 4.

## ADR-025: Orders the Ledgers Need
- **Status:** Accepted (`#6`; the operator widened the crate lock to `crates/sim`)
- **Decision:**
  1. Projects have IDs of their own, since places in a queue change. `CancelProject` scraps the goods on the site, as a method switch scraps old equipment. `MoveProject` keeps goods and progress.
  2. Each country has its own income tax, set by `SetIncomeTax` from 0% to 100%. `income_tax` in `economy.ron` is only the rate a campaign starts with. Laws (`#8`) may limit it.
  3. Demand is recorded by class (needs, forces, inputs, construction, luxuries), and supply by the building that made it, so both can name who is behind them.
  4. `F8` shows debt, the credit limit, and what is left of it. Bonds do not exist in the simulation, so there is no bond register (operator's decision). They need an issue of their own.
  5. The player governs the first country of the scenario (ADR-014). Controls for other countries' property are not offered; `World::submit` refuses such orders anyway.
- **Consequences:** The state pays for goods that a cancelled project wastes.

## ADR-026: Save Version 4
- **Status:** Accepted (`#6`)
- **Decision:** Version 4 adds project IDs, income tax by country, and the records of ADR-025 item 3, plus what earned and cost each pop, and who a treasury was paid by. Saves of versions 1 to 3 load with the tax rate of their own rules. What they did not write down appears as "Not recorded by an older version" until the next weekly or monthly settlement replaces it.
- **Consequences:** `save_v4.bin` joins the fixtures that must never be regenerated.

## ADR-027: Map Lens Measures, Live Top-Bar Aggregates & Mutable Audio Cues
- **Status:** Accepted (`#7`; operator approved widening lock to `crates/defs`, `crates/sim`, and `crates/runner` for pure derived measures)
- **Context:** The Standard of Living map lens needs a city-level reading, and the top bar calls for national Price Index and Freight Load indicators (`docs/DESIGN_BRIEF.md` section 2), while `ADR-024` forbids computing economy numbers in the UI.
- **Decision:**
  1. Add three pure derived `Measure`s with `explain_*` functions and no changes to `sim::State` or save format (still version 4): `NodeStandardOfLiving(NodeId)` (population-weighted mean SoL by `Cause::Pop`), `PriceIndex(CountryId)` (mean `PriceOverBase` across domestic markets by `Cause::Good`), and `NationalFreightLoad(CountryId)` (capacity-weighted `LinkLoad` across links touching the country by `Cause::Link`).
  2. `AverageStandardOfLiving(CountryId)` drills down through `Cause::Node` to `NodeStandardOfLiving(NodeId)` and then to individual `StandardOfLiving(PopId)`.
  3. The Shortage lens displays each node's peak `PriceOverBase(NodeId, GoodId)` (`>= +50%` matching `alerts.rs`) and opens that derivation on click. The Military Supply / Fronts lens reports no active fronts or fleets yet (M7/M8) while highlighting existing ports, shipyards, arsenals, sea lanes, and arms stock.
  4. Top-bar Bureaucracy, Research, Readiness, and Unrest stay `–` with milestone tooltips until M6 (`#9`) and M7 (`#11`); a clickable `Alerts` badge opens `F1` Cabinet.
  5. Unobtrusive audio cues (`D7`) use an edge-triggered `CueTracker` for interrupts, refusals, and new alerts, controlled by a visible top-bar mute toggle; on macOS, soft synthesized WAV chimes play asynchronously via `afplay` on a background thread with zero new Cargo dependencies.
- **Consequences:** Every map reading and top-bar number opens its exact derivation and 10-year sparkline; saves and `blake3` hashes are unchanged.

## ADR-028: Laws and Government Rules Are Data in `governance.ron`
- **Status:** Accepted (`#8`)
- **Decision:**
  1. Laws, and every number of politics, administration, research, and colonies, live in `governance.ron`. As with `economy.ron` (ADR-017), `crates/defs` has a built-in one until `data/` brings its own, because `data/` was outside the lock of `#8`.
  2. There are three kinds of law, and one of each is in force: trade, taxation, and colonial. A law sets the range of rates a government may order; `SetTariff` and `SetIncomeTax` still set the rate. `EnactLaw` takes effect the next day and moves forbidden rates to the nearest allowed one.
  3. The starting laws allow what the ledgers offered before: tariffs up to 500% and income taxes up to 100%.
  4. A law may need a tech, and changes the approval and clout of the groups it names. The operator approved the law names and their stances.
- **Consequences:** Enacting a law costs nothing and never fails for lack of support. Resistance to reform needs an issue of its own if the game wants it.

## ADR-029: Interest Group Clout, Approval, and Unrest
- **Status:** Accepted (`#8`)
- **Decision:** Counted on the first of each month and stored, so that approval changes when a player would expect it to and each term stays inspectable.
  1. `strength = sum over pops of followers * sqrt(1 + savings per head / wealth_unit)`, times what laws add; clout is the group's share of all strength in the country.
  2. `approval = living_weight * (living - expected_living) + wage_weight * scarcity(real wage, 1) - tax_weight * income tax + laws + sum of interest * average tariff`. 0 is indifference. There is no smoothing: last month's anger is not a cause that anyone could act on.
  3. Real wage is how many times over a wage buys all needs of the people it feeds at local prices, before tax. The reference wage at base prices is 1.
  4. Workingmen have no stance on tariffs as such. Theirs moves through prices, real wages, and living standards, which is the causal chain of Gate #4.
  5. `unrest = sum of clout * min(1, -approval / unrest_at)` over discontented groups. Nothing follows from it yet.
- **Consequences:** Gate #4 holds for each of 20 harvests: a 100% British grain tariff raises grain prices by more than 5% and lowers the real wage of workingmen by more than 3% over half a year. Their total approval can still rise in some months, because living standards move for other reasons; the real wage term always falls.

## ADR-030: Research in Three Branches
- **Status:** Accepted (`#8`)
- **Decision:** Universities (by last week's activity) and clerks earn points every week. `SetResearchShares` splits them over the branches in permille, and each branch works on one tech at a time. Points without a tech wait in their branch, as does what a finished tech leaves over; progress on a tech that was put aside is kept. No point is lost.
- **Consequences:** `SetResearch` now replaces only the tech of the same branch. There is no queue of techs; `#9` can offer one in the UI by sending the next order.

## ADR-031: Bureaucracy and Frontier Colonies
- **Status:** Accepted (`#8`)
- **Decision:**
  1. Bureaucracy is not stored: it is what clerks provide, less what governing the population and each colony ties up. If it runs short, all colonies of a country slow down alike.
  2. `ClaimFrontier` needs a direct link from a node the country owns, with a port at both ends if it is a sea lane, and a law that allows colonies. The first claim to a frontier excludes others until `AbandonColony`.
  3. The state orders a month of supplies at the frontier's own market, paid as `ConstructionMaterials`. Traders bring them because the price rises, so ports, capacity, and distance count without rules of their own.
  4. `growth = growth_per_month * law * techs * bureaucracy share * share of the scarcest good`. Goods are used in proportion. At 100% the node, its people, and its buildings belong to the country.
- **Consequences:** Britain needs about four years for the West African Coast. A colony ends with its frontier, so nothing about it remains in the state.

## ADR-032: Save Version 5
- **Status:** Accepted (`#8`)
- **Decision:** Version 5 adds laws, research by branch, interest group standing, and colonies to the state, and governance to the embedded definitions. Saves of versions 1 to 4 load with the built-in governance, less what refers to goods, groups, or techs that they lack; with the starting laws; and with the tech they were researching in its branch. They keep their rates.
- **Consequences:** `save_v5.bin` joins the fixtures that must never be regenerated.

## ADR-033: Military Rules Are Data, and Designs Are Lists of Parts
- **Status:** Accepted (`#10`)
- **Context:** Section 4 of the brief asks for hulls, drives, bunkers, armor, and guns whose tonnage, speed, and range follow from physics, but gives no formulas.
- **Decision:**
  1. Yards, hull weight, the Admiralty coefficient, endurance, supplies, and readiness live in `military.ron`. As with `economy.ron` (ADR-017), `crates/defs` has a built-in one until `data/` brings its own.
  2. A design is up to eight different components with counts. A ship has exactly one hull, an engine or sails, a bunker if an engine burns coal, and no more load than the hull carries. An army has infantry and artillery. Every other list is refused with a `DesignFlaw`, and components without their tech with `MissingTech`.
  3. `displacement = load + hull_weight * capacity`; `knots = (coefficient * horsepower)^(1/3) * displacement^(-2/9)`, the Admiralty formula; `range = km a day * min(endurance, days of coal)`. Everything else is a sum over the components, so each contributes a term of its own.
  4. `explain_design` needs no saved design, so that a designer screen can show numbers while the player edits.
- **Consequences:** Designs cannot be renamed, changed, or deleted; the UI can number them. Weather, wear at sea, and coal used by slower cruising are not modelled.

## ADR-034: Shipyards and Arsenals
- **Status:** Accepted (`#10`); ADR-040 takes the men who replace losses from the population
- **Decision:**
  1. Each yard has its own queue, next to the civil one of its node. Orders take their IDs from the same numbers as projects, so `CancelProject` and `MoveProject` work on both.
  2. The state buys the materials of the first order at the yard's own market, in the class of construction (ADR-006) and paid as `ConstructionMaterials`. What the place does not make has to come by freight.
  3. Work is measured in tons of displacement or in soldiers, and never gets ahead of the scarcest material. A yard without a product works at the pace of its last week: its staff, inputs, and equipment. One that also sells something, like an arsenal, has hands to spare for the state, so only its size and equipment count; otherwise a yard that cannot sell its product would never finish an order.
  4. One finished order becomes one fleet or army at the yard's node, with empty stores.
- **Consequences:** A yard that needs a good which local industry uses up first waits, as London does for sailcloth. Soldiers are not taken from the population yet; `#12` needs that for losses. Formations cannot be split, merged, or disbanded.

## ADR-035: Supply, Readiness, and Coaling
- **Status:** Accepted (`#10`); ADR-038 and ADR-040 add foreign ports and enemy territory
- **Decision:**
  1. Fleets and armies at a node of their own country fill their stores at its weekly market, right after the basic needs of pops and before industry (ADR-006, priority 2). The treasury pays as `PublicPurchases`, with one term for each formation.
  2. They use up supplies every day: coal at full steam under way and a small share of it in port, arms and grain by displacement or number of soldiers.
  3. `readiness += speed * (supply - readiness)` each day, where supply is the share of the day's needs that was there, weighted by cost at base prices. The whole day is stored, so the breakdown is exact.
  4. A coaling port is any port of the own country. A fleet can go wherever a chain of sea lanes no longer than the range of the coal *on board* leads, to a port of its own country. Armies move at the pace of freight and only over links between nodes of their own country.
- **Consequences:** Cutting links starves whoever lies behind them without a rule of its own. Foreign ports and enemy territory wait for treaties and fronts (`#12`).

## ADR-036: Save Version 6
- **Status:** Accepted (`#10`)
- **Decision:** Version 6 adds designs, unit orders, fleets, and armies to the state, and military rules to the embedded definitions. Saves of versions 1 to 5 load without any forces and with the built-in rules, less what refers to goods or buildings that they lack.
- **Consequences:** `save_v6.bin` joins the fixtures that must never be regenerated. `crates/app` names every `Cause` exhaustively, so the operator allowed `#10` to add the names of its nine new terms in `crates/app/src/facts/causes.rs`, outside its crate lock.

## ADR-037: F9 Designs & Forces UI, National Readiness & 1836–1860 Balance
- **Status:** Accepted (`#11`)
- **Context:** M7a (`#10`) added military rules, designs, yard queues, and supply to `crates/sim`, but nothing was projected into `Snapshot` or shown on screen, and London's sailing ship stalled on cloth while arms output shrank over five years.
- **Decision:**
  1. Project `unlocked_components`, `designs`, `yard_orders`, and `formations` onto `Snapshot`, and add `Measure::{YardWork, DesignStat, Readiness, NationalReadiness, Upkeep, Stores, Range}` (zero save-format impact; `NationalReadiness` is computed in `crates/runner` as the mean readiness of a country's active formations and omitted when a country has none).
  2. Unsaved F9 drafts compute live stats and costs via `sim::explain_design`, open clickable `Vec<Term>` derivations in the Inspector (`Subject::DraftStat`), and display typed `sim::DesignFlaw` errors in plain words.
  3. Omit the Mission column from F9's Fleets & Armies table until M8 adds missions, patrols, and fronts (operator decision, matching ADR-025's bond-register precedent); show Status (`At anchor`, `In garrison`, `Under way → <Node> (<days>d)`, `→ Ordered to <Node>`) and Move controls instead.
  4. `Facts::pending_move` reads `snapshot.waiting` oldest-first and disables the Move control once a move is queued today, matching `sim`'s rule that a second same-day `MoveFormation` has no effect.
  5. Tune `data/components.ron` for 1836–1860 pacing (wood-and-sail → side-lever/screw steam → compound turbine & early ironclads, moving sailcloth to `full_sail_rig`) and tune `manual_harvest` / `musket_smithing` / `precision_arsenal` in `data/methods.ron` so London builds sailing ships and all powers' arsenals sustain fleet/army arms stores over 5 years while preserving Gate #4 grain-tariff causality.
- **Consequences:** Every top-bar indicator is now live; all F9 numbers open inspectable derivations; `data/*.ron` validates cleanly and `cli --years 10 --seed 42` remains deterministic.

## ADR-038: Relations and Treaties
- **Status:** Accepted (`#12`); supersedes free transit in ADR-021 item 5; ADR-076 adds spheres and customs unions, ADR-077 partitions
- **Decision:**
  1. All numbers of diplomacy and war live in `diplomacy.ron`, built into `crates/defs` until `data/` brings its own, as in ADR-017.
  2. Relations are one number for each pair of countries, derived and never stored: tariffs between them, pacts in force, a war, and past deeds. Only the deeds are stored; they fade by 2% a month.
  3. `ProposePact` offers a trade, transit, defensive, or alliance pact, and the partner has 60 days to `AnswerPact`. Either side can `EndTreaty`, which harms relations. The acceptance score advises whoever answers; the simulation never answers for a country. The AI of `#13` should sign from 0 on.
  4. A trade pact takes 50% off the tariffs that both sides ordered, and leaves the orders alone, so the full rates return when it ends. Every tariff reading shows the rate that is really charged.
  5. Goods cross a third country only with a transit pact between it and the country of origin. The pact also lets fleets and armies stay and buy supplies. When it ends, they go home.
- **Consequences:** Goods between two countries that share no link or sea lane need a transit pact, or do not move.

## ADR-039: Diplomatic Plays and War
- **Status:** Accepted (`#12`); item 2 and the consequences superseded by ADR-075
- **Decision:**
  1. `StartPlay` names up to four demands: cession of a node that is not a capital, a treaty port, or reparations. After 60 days, or when either leader declares it, a play becomes war. Before that, either leader can `Concede`: the target grants the demands, the other side drops them. Later only the target can.
  2. Allies of both sides join when the play starts, and defensive pacts count for the target only. Whoever is bound to both sides, or is already engaged, stays out. A country takes part in one play or war at a time.
  3. War ends all treaties between the sides and stops all trade between them. Only the leader of a side makes peace, for everyone.
- **Consequences:** Allies cannot refuse, and nobody can join later. Both would need orders of their own.

## ADR-040: Fronts, Fleets, and Losses
- **Status:** Accepted (`#12`)
- **Context:** Section 5 of the brief asks for fronts that move with manpower, equipment, readiness, and supply, but gives no formulas.
- **Decision:**
  1. `power = thousands of soldiers * firepower for each thousand * strength * readiness * (0.25 + 0.75 * supply)`. A fleet counts ships and guns instead of men, times `1 + 0.1 * armor`. Each factor is a term of `explain_power`.
  2. Every link between nodes of enemies is a front, and a sea lane is one where no other link joins them. Armies with a `Mission::Front` attack from their node; armies there without orders defend it, and so do its people as militia. The front moves by `0.1 * (attack - defense) / (attack + defense)` of the way a day, only while the attack is stronger. A landing has half its power, times the control of the sea lane.
  3. Fleets with a `Mission::SeaLane` control a lane by `(own power - enemy power) / (100 per 1,000 km)`, from 0 to 1. They close that share of `links.open` if the enemy holds a port at one end, for neutral ships too.
  4. Both sides of a battle lose up to 1% of their strength a day, by the enemy's share of all power there. Below 20%, a formation gives up its mission. The militia has no losses.
  5. At rest at home, a formation regains up to 10% a week. The state buys the materials like any others for the forces, and soldiers leave the people of the node.
- **Consequences:** New formations are still raised without taking people (ADR-034). A country without any army can hold off small landings only.

## ADR-041: Occupation, War Score, and Peace
- **Status:** Accepted (`#12`); ADR-077 adds exhaustion to item 3
- **Decision:**
  1. A node taken in battle is occupied, not owned. Its owner gets no taxes from it and gives no orders there, it pays and charges no duties, and nobody migrates from or to it. The occupier's armies can stay. Its owner can take it back.
  2. The war score runs from -100 to 100: the share of the enemy's people in occupied nodes, war goals held, losses in battle, and sea trade stopped. Losses count as a share of all forces of a side, because both sides of a battle lose the same amount of power.
  3. `OfferPeace` waits for the enemy's `AcceptPeace`. The acceptance score weighs the war score and weariness against what each demand costs. From a war score of 75 on, an offer that would be acceptable is signed at once, so a beaten country cannot refuse forever.
  4. A ceded node changes its owner with its people, buildings, and civil queue. Orders in its yards end, and who has a say in politics is counted again that day; opinions wait for the monthly count. Taxes, duties, and markets follow the owner without rules of their own. All other occupied nodes return, all blockades end, and a truce of five years follows.
  5. A treaty port takes the winner's goods free of duty and admits its forces, until the winner ends the treaty. Reparations are 10% of the income tax for 260 weeks, booked under `IncomeTax` with a term for the other country, since a new `Posting` would reach outside the lock.
- **Consequences:** Neither side can win a war without an offer that somebody makes; `#13` has to make them for the AI.

## ADR-042: Save Version 7
- **Status:** Accepted (`#12`)
- **Decision:** Version 7 adds treaties, past deeds, wars, fronts, and occupied nodes to the state, strength, materials for repairs, and missions to formations, and the rules of diplomacy to the embedded definitions. Saves of versions 1 to 6 load without treaties or wars, with forces at full strength, and with the built-in rules.
- **Consequences:** `save_v7.bin` joins the fixtures that must never be regenerated. As in ADR-036, `crates/app/src/facts/causes.rs` names the new terms, outside the crate lock but allowed by the operator.

## ADR-043: Rivals Act Through the Player's Commands
- **Status:** Accepted (`#13`); who is played in item 1 superseded by ADR-056; ADR-075 has rivals act every week in a crisis; ADR-077 changes how armies pick fronts in item 4
- **Decision:**
  1. The first country of a scenario is the player's. Every other one acts once a month, at the end of the monthly stage, one after the other: it studies, builds, arms, negotiates, seeks peace, and gives missions. `enabled: false` in `ai.ron` stops them all.
  2. Rivals give `WorldCommand`s that pass the same checks as a player's and take effect at once. They are not written to the command log. They follow from the state alone and draw no random numbers, so a replay of the player's commands brings them back.
  3. All thresholds live in `ai.ron`, built into `crates/defs` until `data/` brings its own, as in ADR-017.
  4. An army only aims at fronts it can reach, and attacks where it has 1.25 times the defense. Nobody queues the same building, method, or link twice.
- **Consequences:** Saves of older versions get rivals that act from the day they are loaded.

## ADR-044: When Rivals Threaten, Give In, and Make Peace
- **Status:** Accepted (`#13`; the operator chose the temper "opportunistic"); items 1 and 2 amended by ADR-075 and ADR-077, item 1 on the small map by ADR-093, item 4 by ADR-074 and ADR-088
- **Decision:**
  1. `threat = 40 * advantage - 1.5 * relations - 60 + 3 * years of peace (up to 5)`. From 0 on, a country makes demands. `advantage` runs from -1 to 1 and compares the fighting power of both sides with their allies, so a player without forces is a target sooner or later.
  2. `submission = 40 * advantage - 20 - the cost of each demand`. From 0 on, a country gives in without a war. The costs are those of a peace treaty (ADR-041).
  3. A country demands the most populous node across its land border, and a treaty port and reparations from a country overseas.
  4. Pacts and peace offers are signed from an acceptance of 0 on. Every six months a country offers each other one the first pact that both want. In war it offers as many of its goals as the enemy would sign, and settles for less after six months.
  5. On the first of a month in which it is not at war, a rival sends every force that is abroad to the nearest node of its own (the operator's choice). A treaty port still lets a player's forces stay.
- **Consequences:** In ten years, a Britain that does nothing is attacked twice and loses nodes. One that signs the pacts it is offered has no war.

## ADR-045: Diplomacy on Screen
- **Status:** Accepted (`#13`; the operator chose the F10 layout "Powers + dossier"); ADR-078 adds a second page
- **Decision:**
  1. `Snapshot` carries rows for treaties, conflicts, fronts, occupied nodes, and colonies. Every number about them is a `Measure` with its terms. The war score of the second side has the terms of the first with the opposite sign.
  2. The answer to demands that are still being ticked is `Submission` or `PeaceAcceptance`, less one `DemandCost` for each. The shell adds them up, and tests hold the sum against the simulation's own answer.
  3. Everything that happens between countries is in the event log. Run-to-interrupt stops and the audio cue sounds only for what concerns the player and was not their own doing.
  4. The tariff control edits the rate that was ordered. Prices and tables show the rate that is charged, which a trade pact halves.
- **Consequences:** `Mission`, `Power`, and `Strength` are columns of F9, which closes what ADR-037 deferred.

## ADR-046: Save Version 8
- **Status:** Accepted (`#13`)
- **Decision:** Version 8 adds the rules of the rivals to the embedded definitions, and events of diplomacy and colonies to the log. Saves of versions 1 to 7 load with the built-in rules.
- **Consequences:** `save_v8.bin` joins the fixtures that must never be regenerated.

## ADR-047: Rivals Found Colonies
- **Status:** Accepted (`#13`; asked for by the operator)
- **Decision:**
  1. A rival claims the free frontier that is the cheapest to supply, as soon as it has money above its reserve and officials to spare for the whole colony.
  2. The first claim shuts out everyone else, so rivals leave all frontiers to the player for the first 24 months. `head_start_months` in `ai.ron` sets how long.
  3. A claim and an established colony are events in the log. Run-to-interrupt stops for the colonies of rivals, and when one of the player's own is done.
- **Consequences:** An idle Britain loses the West African Coast to France on 1 January 1838, and the Cape Outpost about three years later, because France has a way there only from the coast. Whoever holds the coast keeps France out of both. Prussia has no lane to either, so it founds none.

## ADR-048: Urgent Events Pause Every Speed
- **Status:** Accepted (`#13`; the operator missed an ultimatum at a numbered speed)
- **Decision:** Demands made of the player, a war they are in, a peace offered to them, and a node taken by or from them pause the game at every speed. `Interrupt::is_urgent` lists them. Everything else, such as an offered pact or a colony, still ends only run-to-interrupt. An urgent event is told before others of the same day. `Space` goes on at the same speed.
- **Consequences:** Pausing stays in the runner, so replays and hashes do not change.

## ADR-049: Fifty Years for Twenty Seeds, in a Stage of Their Own
- **Status:** Accepted (`#14`)
- **Context:** Long simulations need an optimized build, and `cargo test` has to stay fast. A release build hides integer overflow.
- **Decision:**
  1. The `qa` profile is `release` with overflow checks and debug assertions. The stages `stability` and `bench` of the full gate use it. `cargo test` skips their targets (`test = false`), but clippy still checks them.
  2. Each of the seeds 0 to 19 runs 50 years twice: with a player who does nothing, and with one who gives an order of some kind every week. A test holds one seed, so its name tells which one failed; the message adds the date.
  3. Checked every week: prices within 25% to 175% of the base price (ADR-006); no pop, purse, or till below zero; the sum of all money (ADR-018); treasuries no more than 10% beyond the credit limit, because of working capital (ADR-019); readiness, strength, and open lanes from 0 to 1; and the number of people within what the birth and death rates allow. Every four weeks, no number anywhere in the state may be `NaN` or infinite.
  4. The busy campaign is also saved and loaded after 25 years, and replayed from its command log. All three must end with the same hash.
  5. Gate #2 (`cli --years 10 --seed 42` in less than two seconds) is a test in `crates/cli`, since `crates/sim` has no clock. The `criterion` benchmarks report times and enforce none; the gate only runs each once.
- **Consequences:** The bounds are what the rules guarantee, not what is good for the game: a slow decline passes. Balance over decades is `#15`. No saved type changed, so saves stay at version 8.

## ADR-050: `--stress` Repeats the Scenario
- **Status:** Accepted (`#14`)
- **Context:** The shipped scenario has 120 markets, 43 buildings, and 56 pops. Copied table rows would test the table alone, not the figures, the Inspector, or the snapshots behind it.
- **Decision:** `app --stress` starts a campaign with the scenario in it as often as needed until Markets, Production, and Population each list at least 500 rows: 12 times today, for 1,440, 516, and 672 rows. The three countries own all copies. It opens with Markets, the scope `World`, and the frame times of `F12`. Rivals rest, because their demands would pause the game. The map shows one copy, so that it costs what it does in a normal campaign.
- **Consequences:** Routing takes its 144 nodes easily since ADR-053, but a snapshot takes the simulation thread 18 ms instead of 0.4 ms, for ten times the figures. Frames do not wait for it. `Fit` shows all copies at about twice the CPU time of a frame, which `#17` has to solve with levels of detail.

## ADR-051: M9b Balance Tuning in `data/` (Zero `crates/` Changes)
- **Status:** Accepted (`#15`)
- **Context:** Baseline 20-seed / 50-year idle telemetry (`ee66c8c`) showed grain at 36% of demand in Week 1, owners hoarding 107.3% of all money (dividends capped at 5 luxury baskets left buildings at 3.0% and treasuries at -29.3%), public building upkeep of 5,129 £/wk in Britain vs ~2,700 £/wk max 15% tax revenue, 32.7/59.4 stalled private buildings, 69.9%–86.4% surviving population, and 37/60 treasuries pinned at the -500,000 credit limit.
- **Decision:** Tune only `data/*.ron` (no `crates/` edits, ADR-006 constants `0.75`, `0.5`, `0.02`, `0.9`, `2.0` untouched, save format remains version 8):
  1. Override built-in `economy.ron` in `data/economy.ron`: `working_capital_weeks: 12.0`, `dividend_share: 0.20`, `storage_weeks: 1.25` (stops 4-week stock buffers from crushing equilibrium prices to `0.5× base`), `luxury_spending: 0.25`, `luxury_baskets_max: 15.0`, and `income_tax: 0.10`.
  2. Copy `ai.ron` into `data/ai.ron`: `soldiers_per_thousand: 18.0` (down from `30.0`, keeping `head_start_months: 24` and `risk_of_war: 60.0`).
  3. Rebalance `data/methods.ron`: raise `open_field_farming` grain `40→60` (`steam_threshing` `65→95`) with lighter farm labor (`600/200→260/100`), raise `manual_harvest` raw cotton `55→115` (`650→320` laborers) and lighten `hand_felling` labor (`450→260`), raise `guild_crafts` fine goods `10→14`, and right-size idle public upkeep for `wooden_slips`, `steam_dockyard`, `sail_quays`, `coaling_wharf`, `classical_academy`, and `polytechnic_institute`.
  4. Expand `capitalists` and `landowners` luxury baskets in `data/professions.ron` (`fine_goods` + `clothing`) so dividends recycle into employment and taxes.
  5. Tune `data/scenario.ron`: keep all 7 crop sites (`production.rs` invariant) while boosting grain exporters (`paris` `2→3`, `lille` `2→4`, `berlin` `3→5`) and trimming Britain (`liverpool` `2→1`, keeping `wigan` `1`) so Gate #4 Corn Laws and Gate #6 Le Havre rerouting hold across all 20 seeds; trim overbuilt heavy industry (`wigan`/`lille`/`ruhr` mines, ironworks, machine works, Berlin arsenal); add `london`/`paris` `luxury_works` `2→3`; trim Britain's oversized ports `3→2`; upgrade `hamburg -> ruhr` canal `1→2` (prevents Ruhr grain starvation); swap Britain's shipyards (`london` `2→1`, `liverpool` `1→2`) so `ui::tests::movement` finishes Liverpool first without relying on London being input-starved.
- **Consequences:** Over 20 idle 50-year seeds: population improves from `69.9%–86.4%` (`75.7%` avg) to `95.0%–98.6%` (`96.6%` avg, and `104.2%` in peacetime experiments without 18 wars vs unarmed Britain); treasuries at credit limit drop from `37/60` to `0/60` (Britain `+175k`, France `+2.20M`, Prussia `+354k` avg); owner share drops from `107.3%` to `2.2%`; stalled buildings drop from `32.7` to `9.3`; SoL rises from `2.58/5.28/1.07` to `4.90/6.41/5.95`; Prussia Year 1 research rises from `0.81` to `2.81` (vs Britain `3.44`); new 10-year seed 42 hash is `640f1a98137b6f23ca44d43c993ac2b7ab1d84c2b7eba3a56d344ee501910192` (`data hash: 9d57361083aaf4542f0c7e2858641f74ceb8b622a5a78df8cdf2e8e7d1c5842f`, `0.207 s`). Save format stays v8; moving optional built-in `.ron` files to required remains deferred.

## ADR-052: M9b UX & Design-Intent Audit (Code-Verified; macOS Visual Checks Pending)
- **Status:** Accepted (`#15`)
- **Context:** Audited `F1`–`F11`, all 6 map lenses, Inspector derivations, palette, Event Log, Watch List, and audio cues against `docs/DESIGN_INTENT.md` (`D1`–`D7`).
- **Decision:** Record audit findings honestly without changing `crates/`:
  - `D1` (1836–1914 Earth, tabular console): Pass — no sci-fi/3D/RPG sprawl; all 10 goods, 12 nodes, 3 powers, 2 frontiers live.
  - `D2` (one physical freight graph): Pass — trade, colonies, yard orders, and unit supply share the same links/berths; note `SLICE-ONLY` Floyd-Warshall retires in `#16`.
  - `D3` (native single-window dark console): Pass — `use_theme` enforces dark mode (`MIN_WINDOW_SIZE` `1280×720`), single window, docked split-pane (`F1`, `F3`–`F11`, `F2` map focus), collapsible Inspector/Watch List/Event Log, `⌘K` palette, `⌘[`/`⌘]` history.
  - `D4` (one-click pure derivations): Pass — every ledger cell, top-bar indicator, map lens tooltip/click, unsaved `F9` draft stat, and `F10` demand answer opens clickable `Vec<Term>` breakdowns + 10-year sparkline (`<= 0.01` tolerance tested).
  - `D5` (component designer & supply-driven fronts): Pass — `F9` validates drafts via `DesignFlaw`, computes Admiralty speed/range/tonnage/cost live, queues yards, shows `Mission`/`Power`/`Strength`/`Readiness`; `F10` handles treaties, plays, fronts, blockades, peace.
  - `D6` (single-player sandbox, non-railroaded): Pass — no multiplayer; note campaign still launches only as Britain/seed 42 with no save/load/country picker UI yet.
  - `D7` (mutable unobtrusive audio cues): Pass — edge-triggered `CueTracker` with top-bar mute toggle; macOS WAV synthesis via `afplay` (no-op on Linux).
  - **UI honesty gaps (all explicit, none faked):** `F8` notes bonds are not yet modelled; no campaign save/load/country/seed picker yet.
  - **Sim bug noted outside `#15` crate lock (fixed in `#16`):** `crates/sim/src/ai/industry.rs:169` (`widen_full_link`) selects the global highest-load link before checking whether the AI country owns either endpoint, so a congested foreign link blocks an AI from widening its own links. Fix in a `crates/sim` issue.
- **Consequences:** All Phase 1 UI/UX pillars are verified in code and headless tests; final macOS visual checks stay tracked in `docs/STATE.md` under `awaiting_operator`.

## ADR-053: Markets Call for Their Cheapest Suppliers
- **Status:** Accepted (`#16`); supersedes ADR-007; how much a market wants at a price is amended by ADR-088
- **Context:** Phase 2 needs about 2,500 nodes, 6,000 links, and 50 goods. Floyd-Warshall grows with the cube of the nodes, and trying every seller for every market with their square. Blockades, upgrades, wars, pacts, and occupation change ways at any time.
- **Decision:**
  1. For each good, one search (Dijkstra) starts from all sellers at once, at the prices they ask, and finds the cheapest goods at every node. Goods that may go on through a country (ADR-038) are kept apart by origin; all others share one place per node, since they can only serve its country.
  2. Each market calls for goods from its own country, from frontiers, and from abroad (from each country with transit rights there separately). The call that earns the most per ton is booked first, at the rates of that moment. A market calls again until it wants no more, or until nothing pays.
  3. When a seller sells out, or a link becomes dearer or full, only what was reached through it is looked for again, and only until no better offer than the next call can turn up.
  4. Nothing is kept between two weeks. A blockade, an upgrade, or a war therefore counts at the next dispatch without any notice to a cache.
  5. A route has no limit on its links. It cannot come back to a node.
  6. Equal offers go by ID. No `HashMap`, no clock, no threads.
  7. Budgets at full size, held by a test of `crates/cli` in the `stability` stage: the median day without trade in 1/240 s (speed 5), and the median week in 7/3 s (speed 2). Medians, because a busy machine slows single days; a few slow ones therefore pass.
- **Alternatives:** The old semantics without the limit of three links, by a search from every seller, gave the same hash as Floyd-Warshall over 20 seeds of 50 years, but took 6 to 35 s for a week at full size. One call per market instead of one per source took a third less time, but trade then hardly turned when Le Havre changed hands: its British share rose by 3 points for one seed, where the old routing gave 11.
- **Consequences:**
  - Full size on one core: on the operator's Mac (Apple M5 Pro), a week takes 0.41 s, which keeps up with speed 3 (0.7 s) but not with speed 4 (0.23 s). In a Linux container it takes 0.5 to 1.6 s, depending on what else its host does. Speeds 4 and 5 therefore run slower than labeled on such a map. Frames do not wait for it (ADR-003). The slice got faster: ten years in 0.15 s.
  - Among sellers of one country, the search keeps the cheapest at each node. Behind a border the tariff depends on the price at the origin (ADR-021), so another one may be cheaper there. On random maps with tariffs up to 49%, over 95% of the offers are still the cheapest.
  - Fifty idle years over 20 seeds: population 96.4% of the start (95.6% to 98.0%), 9.9 of 62 buildings stalled, no treasury below zero. Before, 96.6%, 9.3, and none. Prussia's average treasury falls from £353k to £245k.
  - A quiet day used to look at all 88,000 known shipments for those that arrive, which took 3.7 to 4.9 ms on a busy host and made the test of the budget fail at random. `Shipments` now keeps a calendar of arrivals next to its list: 0.9 to 1.3 ms on the same host. The calendar follows from the list and is not saved.
  - Shipments that arrived over a week ago leave the state on market days, not daily. No saved type changed, so saves stay at version 8. The hash of a campaign changes.

## ADR-054: One Look at the World for All Figures
- **Status:** Accepted (`#17`, first step); amends ADR-024 item 2; items 2 to 4 amended by ADR-096. The time limits are proposed to the operator with the pull request
- **Context:** A snapshot of the made-up full-size world (ADR-053) has 1.18 million figures, and working them out took 227 s in a Linux container. About 200 s of that went into listing them: for every node that a country could demand of another, `demandable` looked up all buildings and people anew to see whether it has a port. Net flows took 34 to 44 s, link loads 8 to 13 s, stocks 4 to 10 s, and the costs of demands 2.5 s, because each figure searched all shipments, buildings, or people.
- **Decision:**
  1. `sim::Overview` looks once at everything and remembers what is where, whose it is, what moved this week, and how any two countries stand to each other. Its `explain_*` hand that to the same derivations that `World` feeds by a search, and all other derivations are those of the world. It lives as long as one set of figures.
  2. The figures are listed kind by kind, in the order of the map that a snapshot keeps them in. Sorting them afterwards took longer than working them out.
  3. The history gets values without terms, since it keeps none.
  4. `crates/runner` shares the figures among all cores but one, which is left to the UI. Each figure follows from the world alone, so threads cannot change it. Maps with fewer than 5,000 figures, such as the shipped one, use one thread. `crates/sim` still has none.
  5. Limits: on the operator's Mac, a snapshot should take at most 0.1 s, which is a day at speed 3, and so should the weekly history. The `stability` stage of the gate allows 1 s for each, a day at speed 1, because timings in a container vary by a factor of two and more. The test takes medians, has 600 pacts in force, and counts the time to clear the snapshot away.
- **Alternatives:** Figures only for what is on screen would cost far less, but change the snapshot contract in `crates/defs` and every screen, so that is for the operator to decide. Keeping figures from one day to the next would need word of everything that changes them.
- **Consequences:**
  - In the container, a snapshot takes 0.20 to 0.35 s and the weekly history 0.20 to 0.30 s. On the operator's Mac (Apple M5 Pro), they take 0.075 and 0.069 s, within the limits.
  - No figure of the shipped map changed: all 9.5 million of three campaigns of ten years are the same, bit by bit, as before. A test keeps comparing the index with a search, in peace and war, and at full size for a sample. The state hash and saves did not change.
  - Even within the limits, a full-size week at speed 3 takes longer than its 0.7 s: 0.41 s for the simulation, and 0.59 s for seven snapshots and the history, 1.0 s in all on the Mac. At speed 2 it fits into its 2.3 s. For more, snapshots have to hold fewer figures.
  - Ten years of history would hold 522 values of each figure, 4.9 GB at full size. ADR-071 bounds that.

## ADR-055: A Living for Everyone, Not Only a Job
- **Status:** Accepted (`#41`; the operator approved the model and the targets); targets from 1906 on for people without a living and for growth replaced by ADR-091; a business that ran out of cash no longer stays closed, as item 4 of ADR-018 had it; ends item 4 of ADR-020 (nobody changes profession)
- **Context:** 65 to 80% of all workers had no job, and whoever had none had no income. Britain shrank to 72% of its people by 1914. Jobs alone cannot fix that: most people of 1836 lived on land, service, or the state.
- **Decision:**
  1. Workers are asked in this order: jobs of buildings, state offices, the army, service, a plot of their own. Owners live on their property. Only who is left has no living, and `explain_unemployment` lists all of these.
  2. Officials: 3 for every 1,000 people governed. Soldiers: those of the real armies, but at least 5 for every 1,000 people as guards and garrisons, at 80% of their usual wage. The treasury pays both, and only from money it has: without any it dismisses them, so neither can cause a debt.
  3. Service: people spend a tenth of what they have beyond their usual savings each week on the work of neighbors who have no job.
  4. Plots: each node has a fixed number (`plots` in `scenario.ron`). A family on one provides 80% of its basic needs itself, and only the rest reaches the market. Plots do not grow with the people, so industry has to take in the rest.
  5. Owners of a country fill up businesses that have less than half a week of costs, and private projects that lack money, for at most a quarter of their savings a week. Once a month they build what pays for itself the soonest, within two years, with money set aside for that project. A cancelled one pays back what is left. They do so in the player's country too.
  6. Each month a twentieth of those on a plot or without a living may learn a trade that has more jobs than people at their node. Owners neither leave nor are joined.
  7. Methods that make goods employ twice as many people as before. Rivals want 15 soldiers for every 1,000 people instead of 18, which France's growth needs.
  8. The rates are in `data/livelihoods.ron`. No money is made or lost by any of this.
- **Targets, for each of 20 seeds with Britain idle, and what was measured (average, range):**

  | | Britain | France | Prussia |
  |---|---|---|---|
  | No living 1836–45, owners not counted | ≤ 10%: 3% (2–4) | ≤ 5%: 0% | ≤ 5%: 0% |
  | No living 1906–14 | ≤ 25%: 11% (6–18) | ≤ 20%: 2% (1–6) | ≤ 25%: 1% (0–5) |
  | Basic needs met 1906–14 | ≥ 60%: 78% (68–86) | ≥ 75%: 90% (84–94) | ≥ 70%: 91% (81–97) |
  | People ruled in 1914, of those at the start | ≥ 120%: 139% (126–153) | ≥ 220%: 244% (235–252) | ≥ 175%: 199% (187–207) |
  | Lowest treasury | ≥ £0: £1,075k | ≥ £0: £239k | ≥ £0: £235k |

- **Consequences:**
  - `crates/sim/tests/stability/prosperity.rs` holds the targets, one test for each seed.
  - The targets are for an idle Britain. An idle France is conquered down to about its old number of people, and 21 to 40% of its workers have no living by 1914; an idle Prussia grows to 139%, with 14 to 30%.
  - Two thirds of Le Havre's trade and more are now with Britain even before a war, a third before. So the test of its conquest asks that the French part shrinks by a tenth, instead of the British one growing by five points.
  - Owners build in every country, so tests that need a fixed number of buildings (the harvest, a rival's reserve, what a rival builds) set `owners.projects` to 0.
  - Capitalists and landowners no longer count as people without a living, and the money set aside for projects counts toward the sum of all money.
  - Grain tariffs move the price of bread less, because families with a plot buy little. The test of the Corn Laws asks for 2% on prices and wages instead of 5% and 3%.
  - An idle Britain still piles up money: treasuries hold 75% of all money by 1914 (`#46`).

## ADR-056: Anyone Can Be Played, and Everyone Else Sets Their Taxes
- **Status:** Accepted (`#41`, at the operator's request); amends ADR-043 item 1 and ADR-044
- **Decision:**
  1. `player` in `scenario.ron` names the country that waits for commands, or none. `--play <country>` or `--play nobody` of the app and the cli choose another before the campaign starts. It is part of the definitions, so a save keeps it, and a command log replays only with the same choice.
  2. News go to the played country alone. With nobody playing, only New Year and new colonies are news.
  3. Once a month, every other country raises its income tax by a point while its treasury holds less than £300k, and lowers it by one while it holds more than £600k, from 2% to 25% and never beyond its tax law. It is an ordinary `SetIncomeTax`. Tariffs and laws are left for `#46`.
  4. A rival takes formations that are too weak to attack (`fit_to_fight`) off their missions, and sends armies to its capital. They used to stay at the front without supplies for years, because only those without a mission recover, so wars had no end.
- **Consequences:** A screen for choosing a country is not part of this; it needs the operator's approval of its layout.

## ADR-057: Save Version 9
- **Status:** Accepted (`#41`)
- **Decision:** Version 9 adds livelihoods, plots, the tax rule, and the player to the embedded definitions, and to the state what everyone lives on, the money set aside for private projects, and the new entries of ledgers and savings. A save of versions 1 to 8 gets the built-in rules, plots for half of the workers that each node started with, and its first country as the player. People find their new livings in the first week after loading.
- **Consequences:** `save_v9.bin` joins the fixtures that must never be regenerated.

## ADR-058: Who Earns Freight and Building Money, and Where People Live
- **Status:** Accepted (`#45`; the operator approved the list and the targets); targets for the land and for transport from 1906 on replaced by ADR-091; amends ADR-055 items 1, 6, and 8, and ends "migration abroad waits" of ADR-020 item 3
- **Context:** Freight money went to everyone at both ends of a link, projects built themselves, and extra farmers ended up as servants and soldiers instead of on the land.
- **Decision:**
  1. No new professions. The eight there are cover the work of 1836 to 1914, and a ninth everywhere would add 1.7% to the figures of a full-size world. What is new are ways to earn a living.
  2. **Transport:** crews hired at both ends of a link earn what the link earns, at their usual wage, and share what is left over. If nobody there is free to work, everyone free who lives there shares the money, as before.
  3. **Building:** a site needs a crew of 150 (`building.crew`). Every week it is hired for the days that the goods on site last, and paid in advance by the owners' purse or the state. Without a crew, work waits. Builders are less than 0.2% of all workers, because few sites are open at once; building homes is not part of the game.
  4. **Teachers and clergy** count among the officials.
  5. **Farmers first take the plots** of their node, before the state and neighbors ask for workers.
  6. **Emigration:** each month 2 in 1,000 people without a living move over a link that is open to a foreign or frontier place with free plots, and take their savings along.
  7. Order of the living: jobs, plots for farmers, transport, building, state offices, the army, service, the plots that are left.
  8. The start is more rural: 10,000 farmers more in Britain, 32,500 in France, and 33,500 in Prussia, each with a plot for every worker. More people need more governing, which would have left France without officials for its first colony. So governing 1,000 people ties up 0.3 points of bureaucracy instead of 0.4, about as much per country as before.
- **Targets, for each of 20 seeds until 1914 with Britain idle.** Those of ADR-055 stay as they are. "On the land" are plots, farms, plantations, and logging camps:

  | | Britain | France | Prussia |
  |---|---|---|---|
  | On the land 1836–45 | ≥ 18%: 23% (22–24) | ≥ 28%: 31% (30–31) | ≥ 40%: 44% (43–45) |
  | On the land 1906–14 | ≤ 33%: 28% (25–31) | ≤ 45%: 37% (34–41) | ≤ 48%: 41% (32–45) |
  | Transport 1836–45 | 4–9%: 7.1% (6.5–7.6) | 3–7%: 5.6% (5.2–6.1) | 5–11%: 7.8% (7.1–9.3) |
  | Transport 1906–14 | 2.5–7%: 4.2% (3.8–5.0) | 2–9%: 4.6% (2.3–7.8) | 2.5–9%: 5.0% (3.4–7.2) |
  | Emigrants a year | ≤ 0.3%: up to 0.25% | ≤ 0.3%: up to 0.1% | ≤ 0.3%: 0% |

- The upper limit for French transport from 1906 was 7% when the operator approved the targets, and is 9% since they saw that 2 of 20 seeds miss it. In some campaigns France widens the canal from Lille to Le Havre, and its freight booms. No change to crews, emigration, the order of trades, or the canal at the start prevented that.
- **Consequences:**
  - `crates/sim/tests/stability/occupations.rs` holds these targets, next to those of ADR-055 in `prosperity.rs`, one test for each seed.
  - Of the targets of ADR-055, no living from 1906 is now at 13% (8–20) in Britain, 3% (0–4) in France, and 2% (0–5) in Prussia; needs met at 77% (71–86), 88% (81–95), and 85% (76–95); people in 1914 at 159% (148–170), 240% (229–257), and 218% (204–232) of those at the start.
  - Britain and France keep more people on the land by 1914 than they start with, while in history fewer stayed there: industry grows too slowly to take them in, and treasuries hoard the money for it (`#46`). The balance pass after `#19` sets targets anew.
  - The French share of the trade of Le Havre is smaller before a war than it was. The test of its conquest now asks that it shrinks for every seed, and by a tenth on average over all of them.

## ADR-059: Terms of Work Are Laws
- **Status:** Accepted (`#45`; the operator approved the terms, their names, and how they are shown); item 9 replaced by ADR-091
- **Decision:**
  1. A **land law** says who gets what a plot yields: *Smallholding* (no rent, France), *Tenancy* (a third, Britain and Prussia), or *Serfdom* (half, and whoever lives on a plot cannot leave it or change trade). Landowners receive it. Nobody owes more than they have.
  2. A **labor law** says whether people can be held in slavery. Enslaved people are a pop of their own next to the free people of their trade. Whoever they work for pays for their keep and no wage; those that no building uses are kept by the owners of the place. They cannot move, change trade, or hold an office or serve in the army.
  3. Where the law of whoever governs a place forbids slavery, everyone enslaved there is free within a week, and stays with what little they have.
  4. **Names:** "Serfs", and "Enslaved laborers" and so on, with no softer words. They count as people in every total. They never appear as goods, prices, or property, and no command trades in them.
  5. **What is taken is a figure:** the unpaid work of enslaved people is the wages due less their keep.
  6. They have no say in interest groups. The share of a country's people in bondage adds to its unrest.
  7. A reform costs approval: the groups that gain from bondage like the law that allows it, and lose that when it ends. Nobody is compensated.
  8. No law can bring bondage back, or into a country that starts without it.
  9. Every New Year, a country that nobody plays ends serfdom or slavery once the clout of the groups against it, times how much they mind, outweighs that of the groups for it.
  10. Nobody on the shipped map is a serf or enslaved. A small test world shows that the rules work; `#17` writes the people.

## ADR-060: Save Version 10
- **Status:** Accepted (`#45`)
- **Decision:** Version 10 adds the rules of land, transport, building, emigration, and slavery, the two kinds of law, and the laws and enslaved people of a start to the embedded definitions. The state gains who is enslaved and what they were not paid, transport and building among the livings, the days that a crew is paid for, and the new entries of ledgers, savings, and censuses. A save of versions 1 to 9 gets the built-in rules; every country starts with land of one's own and free labor, whatever `scenario.ron` says today, and nobody is enslaved. Projects under way hire a crew in the first week after loading.
- **Consequences:** `save_v10.bin` joins the fixtures that must never be regenerated.

## ADR-061: What States Tax and Spend On
- **Status:** Accepted (`#46`; the operator approved the rules); amends ADR-025 items 2 and 4, and replaces the tax rule of rivals in ADR-056
- **Context:** The income tax was the only one, and money piled up in treasuries: £2.5M of £3.3M by 1914.
- **Decision:**
  1. **Income tax:** as before, and the only tax that a law limits. No new laws: their categories are an item of the roadmap.
  2. **Land tax:** a share of what plots yield. Landlords pay it on the rent and those who live on a plot on the rest, at most what they have.
  3. **Excise:** a share on top of the price, one rate for comforts and one for necessities. Buyers order less for the same money, and it counts in the real wage that politics looks at.
  4. **Port dues:** pounds for each ton that a sea lane loads or lands, at both ends, part of what freight costs.
  5. **Poor relief:** a share of the basic needs of people without a living, from what the treasury holds.
  6. **Schools:** teachers for every 1,000 people, hired and paid like officials. People learn a trade faster by half for each teacher among 1,000.
  7. Reparations are a line of their own.
  8. Rates and rules are in `budget.ron`, an optional file with a built-in one (ADR-017). At the start: income 5%; land 3% (Britain) and 6%; comforts 6% (Britain) and 4%; necessities 0%; £0.20 a ton; relief 25%; 0.5 teachers. Every treasury starts with £60,000 and no debt. Debts of 1836 wait for the balance pass.
  9. Subsidies, taxes on companies, monopolies, and state land belong to `#47`.
- **Consequences:** Tests in `crates/sim/tests/economy/budget/taxes.rs` show what each tax costs. In Britain from 1838 to 1845, 20 seeds, in the prototype: 10 points more income tax lower needs met by 3%; 20 on land, the savings of farmers by 8%; 20 on comforts, dividends by 17%; 10 on necessities, needs met by 3%; £1 a ton more in port dues, the tons in ports by 49%.

## ADR-062: Bonds, Bankruptcy, and a Treasury That Sets Its Own Rates
- **Status:** Accepted (`#46`; the operator approved the rules); since ADR-094 the first week does not count toward the averages of item 1
- **Decision:**
  1. **Reserve:** 13 weeks of regular spending, averaged over 26 weeks, without what the state builds. Every week, a treasury below half of it sells bonds to fill it, and one above 1.5 times it repays 5% of what is over the reserve. Both also happen while a player sets the rates.
  2. **Lenders:** owners at home first, then those of every country the state is not at war with, each with at most 20% of their savings a week, to all states together and less what they got back. This replaces the £500,000 that nobody lent, so a treasury never goes below zero.
  3. **Interest:** 3%, a quarter of a point more for each year of revenue owed, 2 points more for each of at most two bankruptcies, up to 12%. Nobody lends beyond 20 years of revenue. A twelfth is due every month, and owners pay income tax on it.
  4. **Bankruptcy:** after six months in a row without full interest (a month in which none is due ends the row), half of the debt is written off and nobody lends for five years. As long as that lasts, landed gentry and industrialists approve 5 points less. Relations with the countries of the lenders fall by 20.
  5. **The Treasury sets the rates:** once a month, one tax moves by one step (a point, or £0.02 a ton) toward a surplus that leads to a debt of a year of revenue: a tenth of the distance each year, where what the treasury holds beyond 1.5 times its reserve counts against the debt, at most 15% of revenue, and nothing within 2%. The tax with the least load compared with its ceiling (25%, or £0.60) rises, and the one with the most falls; the excise on necessities is left to players. Income tax stays at 2% or more. With every tax at its floor, relief rises from 25% to at most 50%. With every tax at its ceiling, relief falls to as little as nothing, and it is back at 25% before any tax falls.
  6. Every country does this, a player's too until they set a rate by hand or switch it off. Rivals build, arm, and colonize only with what they hold beyond six weeks of regular spending.
- **Consequences:** Without a year of debt as the aim, treasuries would drain the economy again. If every country keeps the rates of 1836, Britain goes bankrupt in 19 of 20 seeds, and France and Prussia in all of them.

## ADR-063: Price Levels, and Banks That Create Money
- **Status:** Accepted (`#46`; the operator asked for central banks that create money, and approved the rules); amends ADR-006 and ADR-018 item 2; item 1 amended by ADR-088
- **Context:** People and output grow, and coin does not. More money moved no price for long either, because every price returned to its base.
- **Decision:**
  1. **Price level:** the normal price of a good in a country is its base price times the level. Every month the level closes 3% of the gap between what people pay (weighted by sales, averaged over six months) and 80% of base prices, where markets usually settle. Usual wages and freight costs follow it. A link has the mean of its ends, and a frontier that of all countries.
  2. **Banks:** each country has one, from the second year on. Every month it lends new notes to owners, or calls some in: 5% of the gap between wanted and paid prices for every pound in the country, at most 1% of that money. Notes are at most half of it. Owners pay back at most a fifth of their savings in a month.
  3. Owners pay 3% a year on notes, and the state gets it.
  4. **The lever** is the goal for prices, from -1% to +3% a year, 0% at the start.
  5. All countries use the same pound. Exchange rates are not part of the game.
- **Consequences:** All money less all notes is constant, which the conservation tests and the long runs check. The limit on notes ends what a goal can do: with 3% from the start, notes reach half of all money around 1850, and by 1906 people pay 1.1 to 1.3 times base prices instead of 0.8. Raising them further takes a higher `most_notes`: prices rose about sevenfold in a prototype with 90%. Screens compare a price with its normal price; the index in the top bar compares with base prices.

## ADR-064: Targets for Budgets
- **Status:** Accepted (`#46`; the operator approved the targets). Amended in `#19` with the operator's approval: every target holds for the average of the seeds, no longer for each seed. Since ADR-093 the average has tighter ones, and those below are for single campaigns.
- **Decision:** With Britain, France, or Prussia idle or nobody played, on average over 1836–65, 1866–1905, and 1906–13. The average of 20 seeds meets every target. At most 2 of the 80 campaigns may miss one, by no more than 10% of its bound. For the idle country itself there is no such limit, since it may be down to one province by then. Behind each target is the range of all campaigns in `#46`, and then in `#19`:

  | | Britain | France | Prussia |
  |---|---|---|---|
  | Treasury, weeks of regular spending | 6–20: 8.6–18.8, 8.1–18.9 | 6–20: 7.8–18.8, 7.7–18.6 | 6–20: 7.7–16.2, 7.8–16.5 |
  | Debt, years of revenue | 0.3–1.5: 0.6–1.2, 0.6–1.4 | 0.3–3.5: 0.4–1.6, 0.4–1.6 | 0.3–1.5: 0.4–1.4, 0.4–1.51 |
  | Interest, share of revenue | ≤ 6%: up to 3.8%, 4.4% | ≤ 12%: up to 5.7%, 5.2% | ≤ 6%: up to 4.5%, 4.9% |
  | Prices, share of base | 0.6–1.0: 0.70–0.86, 0.64–0.82 | 0.6–1.35: 0.64–1.22, 0.65–1.22 | 0.6–1.0: 0.67–0.97, 0.587–0.91 |

  No treasury holds more than 10% of all money (up to 9.6%), none goes below zero, and nobody goes bankrupt while treasuries set the rates. These three hold in every campaign.
- **Why the rule changed:** Wars differ more between campaigns since `#19`. With an idle Britain and seed 19 Prussia owes 1.506 years of revenue, and with an idle Prussia and seed 14 it pays 0.587 of base prices. With seeds 0 to 59 and an idle country, 3 of 180 campaigns miss a target, and 1 of 180 did before `#19`, so 80 out of 80 was partly luck. In the final state 5 of 180 do, 4 of them an idle France itself. Three changes to how rivals arm and fight only moved the misses to other seeds. Prussia's average debt with an idle Britain did rise, from 1.20 to 1.26 years in 1866–1905 over 60 seeds; the balance pass `#50` may tighten the rule again.
- **Consequences:**
  - `crates/sim/tests/stability/budgets.rs` holds them. Those of ADR-055 and ADR-058 still hold with an idle Britain: needs met from 1906 at 77% (70–85), 84% (80–91), and 85% (80–90).
  - The operator let relief fall below 25% after one of the 80 runs missed its debt. An idle France loses two of three provinces, and in 2 of 60 seeds a third of its workers then lose their living. Relief cost more than £700 a week with every tax at its ceiling, and the debt grew to 4.6 years of revenue. Now it is at most 1.6 in all 60. Relief is below 25% in 2% of the years of an idle France, and never in any other run.
  - The operator lowered the floor for French prices from 0.65 to the 0.6 of the others, since an idle France with one province left can end below it: at 0.64 and 0.65 in 2 of these 20 seeds, and at 0.61 in the worst of 60. Its notes are at their limit of half of all money by then, so its bank cannot stop prices from sinking. A limit of 60% did not help.
  - Ten years take about as long as before, 0.19 s in a container. The shipped map has 2,313 figures instead of about 2,190.

## ADR-065: Save Version 11
- **Status:** Accepted (`#46`)
- **Decision:** Version 11 adds `budget.ron` and the rates of a start to the embedded definitions, and rates, debts, banks, price levels, averages, and the new lines of ledgers, savings, and livings to the state. A save of versions 1 to 10 keeps its money and its income tax. It starts without debt, notes, or new taxes and spending, at price level 1. Treasuries of rivals set their rates from then on, and a player's does so once told to. What a state owed under the old credit stays a treasury below zero until income or bonds make up for it.
- **Consequences:** `save_v11.bin` joins the fixtures that must never be regenerated.

## ADR-066: Full 1836–1914 Earth Map, Spatial LOD Renderer, and Target Policy
- **Status:** Accepted (`#17`; operator approved all 6 design choices before data authoring)
- **Context:** Phase 2 replaces the 12-node North Atlantic vertical slice in `data/` with the full 1836 Earth scenario (~2,500 nodes, ~6,000 links, 50 goods) while keeping `Defs` serialization, shipped save fixtures (`save_v1.bin`–`save_v11.bin`), and Phase 1 slice tests intact.
- **Decision:**
  1. **Data layout:** Full 1836 Earth scenario lives in `data/*.ron` (generated deterministically by `scripts/generate_earth.py` and `scripts/earth/*.py`). The Phase 1 12-node North Atlantic slice is preserved untouched in `data/north_atlantic/*.ron`, and existing slice-specific tests/benches read from `data/north_atlantic/`.
  2. **Geography & network:** Exact 2,500 uniquely named nodes (zero numeric duplicate suffixes) across 12 macro-regions (including 298 uncolonized `Frontier` nodes), projected from real lat/lon (`x = lon * 5.0, y = -lat * 5.0`) with 350+ historical city coordinates (`scripts/earth/city_coords.py`) and Natural Earth 110m land-mask snapping. 6,113 deduplicated links with haversine `distance_km` (4,583 road, 1,078 sea lane, 442 canal/river, 10 early 1836 rail); Suez and Panama start as level-1 overland road portages; single connected component verified at the `defs` edge.
  3. **Countries, goods, and scale:** 56 historical 1836 polities (Texas inside `mexico` on 1 Jan 1836) and 50 historical goods (original 10 keys preserved; `opium` as good #50; 40 buildings, 71 production methods, 13 seasonal crops). Uniform 1:50 population scale (~21.62M simulated people = ~1.08B historical 1836 Earth). All 56 countries start debt-free (ADR-061; since ADR-092, 14 of them owe a tenth of their historical debt) with starting treasuries scaled to `max(£20,000, 13 weeks of estimated regular spending)` per ADR-062.
  4. **Historical sources:** Populations and GDP shares from Maddison Project Database (2020) and Mitchell (*International Historical Statistics*); city ranks from Chandler & Bairoch; industrial/sectoral shares from Broadberry, Hoffmann, and Toutain; land/cropland from HYDE 3.2; serfdom/unfree tenure from Blum (*Lord and Peasant in Russia*, *The End of the Old Order in Rural Europe*); slavery from Drescher (*Abolition*) and Eltis (Trans-Atlantic Slave Trade Database); fiscal regimes from Cardoso & Lains (*Paying for the Liberal State*); vector landmasses and major lakes from public-domain Natural Earth 110m (`scripts/build_coastlines.py` -> `crates/app/src/ui/map/coastlines.bin`).
  5. **1836 serfdom and slavery:** `britain` (1834 abolition) and `qing_china` start on `free_labor` + `tenancy`. `serfdom` applies in the 5 approved polities: `austria`, `russia`, `danubian_principalities`, `korea`, and `japan`. `slavery` applies in 28 polities (`france`, `spain`, `portugal`, `netherlands` with `enslaved: true` pops placed strictly on overseas slave-holding nodes and 0% in Europe, plus `united_states`, `brazil`, `ottoman_empire`, `egypt`, `persia`, `morocco`, `tunisia`, `oman`, `afghanistan`, `bukhara`, `burma`, `korea`, `siam`, `argentina`, `peru_bolivia`, `new_granada`, `venezuela`, `ecuador`, `paraguay`, `uruguay`, `ethiopia`, `sokoto`, `ashanti`, and `madagascar` — 982 `enslaved: true` pop rows total).
  6. **Scalable map rendering (`crates/app`):** Embedded pre-triangulated Natural Earth 110m landmass/lake meshes and coastline outlines (`coastlines.rs`), precomputed static `MapIndex` spatial grid with 3-tier `Lod` (`World`, `Regional`, `Local`), viewport frustum culling, O(1) spatial hit-testing, non-bleeding ownership styling on large maps (suppressing overlapping per-node halos in favor of crisp node fills + domestic link tinting), dense-link fast path, bounded spatial label collision, and snapshot-keyed caches for alerts, shortages, congestion, and blockades (bypassed on `<= 200`-node maps). Verified `3.61 ms` p95 (`1.64 ms` median, `4.23 ms` max) across all 6 lenses × 3 zooms in release builds, and live on macOS Metal at Speed 5 (`7.65 ms` CPU / `3.66 ms` GPU prior to halo removal).
  7. **Target policy (`#41`/`#45`/`#46`):** All existing 78-year × 20-seed slice suites remain unchanged on `data/north_atlantic/`. New multi-seed Earth checks (`crates/sim/tests/stability/earth.rs`, seeds `0, 1, 2` × 1 year + seed `42` × 2 years + save/replay determinism; all 4 seeds × 2 years and seed `42` × 3 years also verified) enforce all hard invariants across all 56 countries (coin conservation, zero bankruptcies, `<= 10%` treasury share, zero unpaid labor in free states) and adapted first-decade targets across the 8 Great Powers (`britain`, `france`, `prussia`, `austria`, `russia`, `ottoman_empire`, `united_states`, `qing_china`); full-Earth 1914 balance retuning belongs to `#50`. In `#19` the operator dropped campaigns of 78 years on the Earth map, which take two hours: long runs stay on the small map, and short ones on Earth cover the rest.
- **Consequences:** `data/` loads cleanly through `defs::load_defs` in `< 0.5 s` with zero save-version or fixture changes; `cli --years 1 --seed 42` produces deterministic state hash `09be55dd452c3c46db43326510fcfb354f4e81b1922605d22e869c09f429e79d` (`data hash: c479725f60de57a337e69f09e3ab483645acd98ca541108cea21560e0a6655b8`) in `76.82 s` on Linux.

## ADR-067: Companies With Places in Several Nodes
- **Status:** Accepted (`#47`; the operator approved the rules)
- **Context:** Each business belonged to the owners at its node. Money earned at one place never built at another, so capital could not follow profit.
- **Decision:**
  1. **Industries:** `companies.ron`, an optional file with a built-in one (ADR-017), groups building types into industries, and a company keeps to one. Farms, ranches, and logging stay with local owners.
  2. **Founding:** in a country with room (one company for every 4,000 owners, at most four of an industry), the owners of the independent business that earns the most make it a company, a share for each pound it is worth.
  3. **Shares** are counted by the node where their owners live, not by person. New ones cost what the old ones are worth. A business has at most one company; the others keep their local owners.
  4. **Week:** places pass on what they do not need, the state takes its tax, and the company comes to the aid of its own places first. It keeps a week of running costs and what it saves for, and pays out its spare cash as fast as a business does.
  5. **Month:** each company starts at most one thing, a level, a new place, or the takeover of an independent business in its country. It takes what pays for itself the soonest, within 104 weeks after tax, from its cash first and then by selling shares. A place with 26 weeks of losses in a row shrinks by a level, and local owners get the last one.
  6. **Specialization:** 1% more output everywhere for each place after the first, up to 10%.
  7. **Names** follow from the home and the industry ("Manchester Textile Company") and are not saved. There are no characters.
- **Consequences:** On the small map every one of 20 seeds has a company with places at two nodes or more by 1914 (`crates/sim/tests/stability/companies.rs`). No rule creates money, and the conservation test counts the cash of companies.

## ADR-068: National Carriers Run Canals, Railways, and Sea Lanes
- **Status:** Accepted (`#47`; the operator approved the rules, and later the part of the crews); amends ADR-058, by which crews got all fares
- **Decision:**
  1. One carrier for each country runs the ends of links that its country governs and gets half of what a link earns for each. A frontier end belongs to the carrier of the other end, and a link between two frontiers to nobody. Roads stay with local carters.
  2. Crews get 92% of the normal fares (85% in the proposal, see ADR-069), and the carrier the rest and all congestion surcharges. Fares themselves stay as in ADR-006.
  3. From that a carrier buys goods for repairs, by the tons and kilometers it moved, at the markets of its country. A link that lacks them carries less, slowly down to half and never below.
  4. A carrier widens its fullest link from a load of 90%, with its own money only. Rushes last a few weeks, so it keeps what it saved for one until the next. Railways need Railroad Charters. States can still widen links.
- **Consequences:** In 12 of 20 seeds, carriers of the small map widen links before 1914; most links there never fill up. A blockade or war costs a carrier money and, in time, capacity.

## ADR-069: Taxes on Profits, Subsidies, Charters, and Ruling a Market
- **Status:** Accepted (`#47`; the operator approved the rules, and later the numbers of item 5); closes item 9 of ADR-061 except for state land; item 2 amended by ADR-094, which also says when rivals sell charters
- **Decision:**
  1. **Profit tax:** a share of what every private business and carrier passes on, taken by the state that governs the place. It starts at 0%, and treasuries that set their own rates go up to 25%.
  2. **Subsidy:** the state pays a share of what companies build, up to 50%. Only players use it (since ADR-094 rivals do too, up to 25%).
  3. **Charter:** for 5% of its worth, a company alone may open new places of its industry in its country for ten years. One for each industry.
  4. **Law on business**, a sixth kind: Partnerships (at the start; three places at most), Joint-Stock Companies, Regulated Companies (nothing held back), and State Companies (nothing held back, half of the dividends to the state). Rivals adopt them like other laws.
  5. **Ruling a market:** a company with more than 60% of what is offered of a good in its country holds back 0.1% of its output for each point above that, at most 4%. The proposal had 0.375% and 15%.
  6. Players control laws, rates, subsidies, and charters, never a company.
- **Why two numbers changed:** Those of the proposal broke a target of ADR-058, that at least 2% of French workers move goods from 1906 on: four of 20 seeds had 1.89% to 1.96%. Less output to carry and less pay for carrying it both cost jobs. With 92% for crews and at most 4% held back, all of 50 seeds keep it, at 2.2% or more. The targets did not change, and the operator approved the new numbers.
- **Consequences:** A tax of 40% instead of 5%, from 1846 on, brings about seven times as much in the first year in each of 20 seeds: £178,000 instead of £24,000 in Britain, £179,000 instead of £24,000 in France, and £113,000 instead of £15,000 in Prussia. Over five years, owners and companies then put 25%, 82%, and 84% less into buildings.

## ADR-070: The Companies Screen, and Save Version 12
- **Status:** Accepted (`#47`; the operator asked for `F2`)
- **Decision:**
  1. `F2` opens Companies. The map is always open, so `M` closes the docked pane instead. `F5` says who runs a link, what it earned, and its state of repair; `F7` has the law on business, and `F8` the two rates and the new lines of the ledger.
  2. Version 12 adds `companies.ron` and the law on business to the embedded definitions, and companies, charters, rates, and new lines of ledgers to the state. A save of versions 1 to 11 gets carriers without cash, Partnerships, no tax on profits, and no companies; from then on its owners found them by the built-in rules. Its treasuries leave the new tax alone.
- **Consequences:** `save_v12.bin` joins the fixtures that must never be regenerated.

## ADR-071: History in Weeks, Then in Quarters
- **Status:** Accepted (`#54`; the operator chose 52 weeks and 36 quarters); amends ADR-024 item 3
- **Context:** ADR-054 left the memory of the history open. On the shipped Earth map it grew by 23.8 MB a week, about 12 GB in ten years. More than half was the list of measures, copied whole whenever anything was built or founded.
- **Decision:**
  1. The list of measures is kept in one part for each kind of measure. A new building changes the parts of buildings, and weeks and quarters share all others.
  2. The last 52 weeks stay weekly, which is what sums over a year read. A week that leaves them joins the latest quarter at once, so there are never more than 52 + 36 = 88 slots. A quarter has 13 weeks. The 37th drops the oldest.
  3. The latest quarter counts among the 36 while it grows, so a long campaign shows between 508 and 520 weeks. Always showing 520 would take an 89th slot.
  4. `Measure::downsample` says what a quarter keeps, and the compiler asks for it with each new measure:
     - **Sum:** what was made, moved, earned, or paid in a week.
     - **Mean:** prices, shares of a workforce, loads, moods, and strengths of the day. Supply and demand too, because what is not sold or delivered comes back a week later and would count twice.
     - **Last:** stocks, people, levels, debts, decisions, progress, and whatever already covers a year or a month.
  5. A mean counts only the weeks in which there was something to measure, so each number of a quarter has a count beside it.
  6. The sparkline divides a sum by its weeks: one line, one scale. A dotted line marks where quarters end, the text below gives the date, and the pointer reads the sum of the quarter too.
- **Memory, worked out by hand:** for 1,333,280 figures, 175,600 of them of kinds that change every week, which is more than any week of the first half year on Earth.

  | part | bytes |
  |---|---|
  | values: 1,333,280 × (52 × 8 + 36 × 9) | 986,627,200 |
  | measures: 16 × (1,333,280 + 88 × 175,600) | 268,577,280 |
  | the lists themselves | 1,000,000 |
  | **bound** | **1,256,204,480** |
  | **measured** by a counting allocator | **1,252,595,040** |

  Without shared parts, the same history takes 2,864,096,736 bytes.
- **Consequences:**
  - On the shipped Earth map, the history grows by 11.0 MB a week in the first 26 weeks, 10.4 MB of it values.
  - The limits of ADR-054 item 5 hold in the container. With a full year behind it, a snapshot takes 0.28 s, and a week of history 0.24 s, against 0.30 and 0.25 s before. On the operator's Mac they take 0.081 and 0.072 s, within the limit of 0.1 s.
  - A quarter hides what happened within it: a bad week in 1840 no longer shows in 1842.
  - Saves, replays, and the state hash did not change. A loaded campaign still starts a new history.

## ADR-072: Full 1836–1914 Technology Tree, Industrial Eras, Hardware Components, and Save Version 13
- **Status:** Accepted (`#18`)
- **Context:** Phase 2 shipped the full 2,500-node 50-good Earth map (`#17`, ADR-066) still using the 14-tech, 16-component 1836–1860 North Atlantic starter catalog. Countries finished the entire tree by ~1855, leaving 60 years of Victorian/Edwardian industrial, social, naval, and military progression unrepresented.
- **Decision:**
  1. **Four Industrial Eras (`TechDef.era`):** Added `era: u8` (`1..=4`, serde default `1`) to `TechDef` in `crates/defs`: Era 1 (1836–1855, Steam & Rail), Era 2 (1855–1875, Steel & Telegraph), Era 3 (1875–1895, Second Industrial Revolution), and Era 4 (1895–1914, Oil, Dreadnoughts & Modern War). `defs::load_defs` enforces `1..=4` and rejects any prerequisite from a later era (`DefsError::TechEraOrder`), alongside DAG acyclicity (`DefsError::TechCycle`). No new simulation rules were added to `crates/sim`; era pacing is driven by prerequisite structure and point costs calibrated to 78-year campaign research output.
  2. **43-tech tree & concrete pairings (`data/techs.ron`, `data/governance.ron`, `scripts/earth/era_methods.py`):** Expanded to 16 Industry, 12 Society, and 15 Military/Naval technologies (preserving all 14 starter keys). Every technology is paired with at least one concrete production method (26 new Era 2–4 methods across Earth's 40 buildings, including Bessemer/open-hearth/electric-arc steel, Solvay chemistry, dynamite mining, mechanical refrigeration, rotary oil drilling, electrical looms/machines, and research universities), law (`imperial_preference`, `graduated_income_tax`, `colonial_protectorates`), administration bonus, colonization bonus, link mode, carrier widening, or hardware component—enforced by `crates/defs/tests/load_defs/tech_tree.rs`.
  3. **35-component Aurora-style catalog (`data/components.ron`):** Expanded hulls (6 tiers: Wooden Frigate → Super-Dreadnought, 900–11,000 t capacity), propulsion (6 tiers: Full Sail → Oil-Fired Geared Turbine, 180–20,000 hp), armor (5 tiers: Oak Bulwarks → Krupp Cemented Steel), naval guns (7 tiers: 32-pdr → 15-inch Super-Dreadnought Turret), bunkers (4 tiers), infantry (6 tiers: Smoothbore → 1914 Field-Grey), and artillery (5 tiers: Smoothbore → Heavy Siege Howitzer). All tiers follow ADR-033's Admiralty speed/range formulas (`~8 kn` frigate to `~22 kn` super-dreadnought).
  4. **Data layout & verification (ADR-066):** `data/north_atlantic/*.ron` remains untouched so all Phase 1 ADR-055/ADR-058/budgets/companies slice suites stay intact. `crates/sim/tests/fixtures/era_slice/` pairs the 12-node slice map with the exact shipped `data/techs.ron` and `data/governance.ron` (drift-checked in `load_defs`) plus 10-good Era 2–4 methods/components so `crates/sim/tests/stability/tech_eras.rs` proves 78-year Era 4 progression without deflation spirals across 20 fixed seeds.
  5. **Save version 13 (`crates/sim/src/save/v12.rs`):** Bumped `SAVE.version` from `12` to `13` to persist `TechDef.era`. Pre-v13 saves deserialize `TechDefV12` and migrate every tech to `era: 1`; added immutable `crates/sim/tests/fixtures/save_v13.bin` and round-trip/migration tests (`persistence/eras.rs`).
  6. **Deferred `crates/sim` mechanics (for operator approval & Claude):** True multi-fuel naval propulsion (burning `oil` instead of `coal` in `ShipRules`), era-ahead-of-time research penalties, and medical army attrition reduction were deliberately left out of `#18` per `AGENTS.md` §6.
- **Consequences:**
  - 1-year Earth CLI hash (`--release --years 1 --seed 42`) changed intentionally due to `TechDef.era` and expanded `data/` definitions to `eafdc7180abe3e7b3089883802377eab5048ec6be6639707bfe4979e77976692` (`data hash: 55eebec329d522f026db7f86989e8b73ae8e95ea286381c94c0c70402bf952b8`).
  - All 173 stability tests (including 20-seed ADR-055, ADR-058, 78-year Era 4/anti-deflation, and Earth stability) and all v1–v13 save migrations pass under `python3 scripts/verify.py`.

## ADR-073: Alerts by Kind of Problem
- **Status:** Accepted (`#58`; the operator chose one row for each kind); amends ADR-027 items 4 and 5, and ADR-052 item 3
- **Context:** Alerts date from a map of twelve nodes, one for each problem in each place. On the Earth map, Britain had 6,894 of them after a year, most of them unchanged for months. The event log also held about 3,000 pacts between other countries. Both were put into words in every frame.
- **Decision:**
  1. `alerts` still finds every problem in every place, with the same thresholds. `problems` groups them by kind, and what the player sees counts kinds: the badges of the top bar and the rows of `F1`.
  2. A row of `F1` opens to its alerts. Shortages open to goods and idle buildings to types first, then to places. The good or type with the most places comes first. Within it, prices are ordered by their rise, and hunger and idleness by how many people or levels they concern.
  3. Totals such as "437,758 people (10%)" are text and not a `Measure`. The list behind the row holds the numbers that add up to them, so I5 holds for each of those.
  4. The event log says when a kind of problem starts, and when it has stayed away for 28 days. Without that wait, a kind that comes and goes with each market would fill the log. This memory is part of the shell and is not saved.
  5. The alert sound follows the same starts. It used to follow the number of alerts, and looked for debt under a name that no alert has.
  6. The event log leaves out pacts between other countries until "Foreign pacts" is ticked. Their wars, colonies, and bankruptcies stay.
- **Consequences:**
  - After a year on the Earth map, Britain has 5 rows on `F1`, and its alerts made 10 entries in the log.
  - A frame of that world takes 0.5 ms in the container instead of 5.9 ms. Each new snapshot costs 4 ms once, 2.5 ms of it to find the alerts.
  - A problem that gets much worse is not told again while it lasts. `F1` shows how far it goes.
  - How often rivals repeat an offer, and why so much is short or idle, are unchanged. The second belongs to `#50`.

## ADR-074: Forces of 1836, and Offers That Were Refused
- **Status:** Accepted (`#19`; the operator chose both); amends ADR-044 item 4
- **Context:** Nobody had an army or a ship for years on the Earth map, so threats, pacts, and demands had no weight. Rivals ordered a whole army at once, and a yard waits for all goods of an order, so it stood still. They also repeated each refused offer every six months.
- **Decision:**
  1. A scenario can list starting forces (`Scenario::forces`). `scripts/earth/forces.py` gives 36 countries roughly their armies and fleets of 1836, at the scale of the population, with an arsenal in each garrison. The numbers are rounded from commonly cited strengths and not checked against a source for each country, which belongs to `#50`.
  2. Rivals order one ship and one army at a time.
  3. A country remembers how much it wanted a pact that was refused or ran out. It offers it again once it wants it by `repeat_offer_at` (10) points more. Signing or a new refusal replaces what it remembers.
- **Consequences:** In the first year Britain gets 55 offers, each once, and none is open on 1 January 1837. Before, there were 110, with 19 open. An offer comes back when something changed: relations, tariffs, or strength.

## ADR-075: A Crisis Is Settled Between Its Two Sides
- **Status:** Accepted (`#19`; the operator's own design, instead of a vote of all great powers); supersedes ADR-039 item 2, amends ADR-043 item 1 and ADR-044 items 1 and 2
- **Context:** Allies joined by themselves, nobody could join later, only one side had demands, and there was no way between giving in and war. In a first draft all great powers voted at a conference. The operator wanted only those who take a side to have a say, with weight by the forces they can bring.
- **Decision:**
  1. **Two sides:** each has a leader, members, and up to four demands. The side that was threatened can make demands too (`AddDemand`), and a war that follows is about both lists.
  2. **Joining:** allies are called and choose. `RefuseCall`, or no answer when war begins, ends the pact and costs relations. The eight great powers may join either side with one demand of their own (`JoinSide`). They are the countries with the most weight: 25 points for all armies of the world, 25 for all fleets, 50 for all wages. Before the first market day, what the jobs in a country would pay stands for its wages. Whoever stays out has no say.
  3. **Conference:** either leader can call one, once. War is then at least 30 days off. Leaders offer deals made of any demands of both sides, and either one can sign the other's offer.
  4. **Who signs:** the leaders. A member who would have to pay has 14 days to agree. If it does not, it leaves the side and faces that demand alone, in a crisis of its own. A member who demanded something and gets nothing thinks 10 points less of its leader.
  5. **Projection:** the power of a force counts for `30 / (30 + days to the place in dispute)`. Armies overseas need ships, 500 soldiers for each, and fleets count for 5% on land. Threat, submission, joining, and deals all use this power.
  6. **Scores of rivals**, each open to the player line by line:
     - *Joining:* `0.5 * (relations with this leader - with the other) + 40 if called + 20 * weakness of this side + 40 * strength with us - 15 if neither is a neighbor - 40`.
     - *A deal:* `10 for the cost of war + what we get - what we give - what each side would get from a war * its odds`, where the odds are its share of the power there.
     - *A member's consent:* the submission of ADR-044 to whoever demands it.
  7. Countries that nobody plays look at open crises every week. A leader calls a conference after 21 days if there is a deal that both would sign, and offers the best of these for itself.
- **Consequences:** Both sides see the same numbers, and no number is random. A country far from the scene, or without ships, has little say, however large. War is still possible: with many equal demands on both sides, or when a member refuses.

## ADR-076: Spheres and Customs Unions
- **Status:** Accepted (`#19`; the operator chose both, with one of each kind for a country); amends ADR-038 items 3 to 5
- **Decision:**
  1. Both are pacts with a leader, offered and answered like the others. A country has one protector at most and is in one customs union at most.
  2. **Sphere** (`Protection`): a great power protects a country that is none. Goods and forces of the protector pass through, it pays 40% less of the tariffs there, on top of a trade pact, and it is called when others make demands. Staying away ends the protection.
  3. **Customs union:** no tariffs and free passage inside. Outside, every member charges what the leader ordered, and trade pacts of the leader hold for all. The members' own rates wait until they leave.
  4. The follower signs by relations, strength, size of the market, how near the leader is, and how large it is itself. The leader offers by relations, nearness, a burden, and how many it leads already. Protection comes before a customs union.
  5. What borders do to trade is looked up once a day for all countries. Before, each pair searched all treaties, which grew with the number of pacts.
- **Consequences:** A bloc moves trade at the next market day, because freight compares prices after duties. A test follows goods into a union and out of it. On the Earth map, France leads Belgium, Bavaria, and Tunisia by 1843, and Austria leads Tuscany and Serbia.

## ADR-077: Pressure: Partitions, Debt, Gunboats, Exhaustion, and Naval Rivalry
- **Status:** Accepted (`#19`; the operator chose all four); amends ADR-041 item 3, ADR-043 item 4, and ADR-044 item 1; its consequences are out of date since ADR-088
- **Decision:**
  1. **Partition:** two countries that both have a way to free frontiers can divide them. Each goes to the nearer one on the map. Claiming one that was left to the other breaks the pact, with the cost of ADR-038. Others are not bound.
  2. **Debt:** a lender can demand `DebtService` of a country that has stopped paying it. Half of its tariffs then go to that lender every week, until nothing is owed. Rivals ask for this before any land.
  3. **Gunboats:** fleets on patrol off a port of the other side add up to 15 points to its submission, by how much of the lane they could close. Rivals send them in a crisis.
  4. **Exhaustion:** each side has its own, from months of war, its losses, and its stopped trade. It adds to how ready it is for peace, and 50 points of it turn a quarter of the country against its government.
  5. **Naval rivalry:** a great power wants 60% of the strongest fleet of any other great power that is no ally, as far as it can pay. Two rivals that both build lose 10 points of relations while they do.
  6. **Several theaters:** armies attack in as many places at once as they can win, and the others defend. Rivals think about peace every week instead of every month, since an offer of a conference ends when the war begins and no longer stands ready for the day of defeat.
  7. **When rivals make demands:** threat gets 25 points against a country that owes them, and 12 for a great power against one that is none. Years of peace count for up to eight instead of five. Trade pacts everywhere had kept all threats on the Earth map below zero for good.
- **Consequences:** The first demands on the Earth map come in the winter of 1841, by great powers on their neighbors. With 20 points instead of 12, or with the 12 for everyone, dozens of countries attacked on the same day.

## ADR-078: The Concert on Screen, and Save Version 14
- **Status:** Accepted (`#19`; the operator chose two tabs on F10 and the wider crate lock); amends ADR-045
- **Decision:**
  1. F10 has two pages. **Powers** is the page of ADR-045. **Concert** has the crises with their stage and days, both sides with power and demands, what the player can do, the great powers with weight and what speaks for their joining, spheres and unions, and partitions.
  2. A deal is ticked together from the demands of both sides. The page shows what it is worth to them and to us. Those sums are not in the snapshot: the shell adds them up from figures that are, as it does for demands (ADR-045 item 2), and a test holds them against the simulation's own.
  3. The Cabinet reports a call to arms, a deal on offer, and a deal at our cost.
  4. **Save version 14** adds starting forces, refused offers, claims of both sides, conferences, deals, calls, partitions, naval races, and the new numbers of `diplomacy.ron` and `ai.ron`. Saves of versions 1 to 13 go on without starting forces, with the demands of their open plays as claims of the first side. `ai.ron` of `era_slice` keeps five years of peace, the number of its time.
  5. The issue names `crates/defs`, `crates/sim`, and `crates/app`. With the operator's consent its lock also covered `crates/runner`, which lists the new figures, `data/`, and `scripts/earth`.
- **Consequences:** A snapshot of the Earth map has 1.312 million figures instead of 1.304 million, and takes 0.33 s in the container instead of 0.26 s.

## ADR-079: Hooks That Turn Themselves On, and Room for Every Gate Stage
- **Status:** Accepted (`#64` part A; the operator approved the plan and declined a GitHub Actions workflow); amends the stages named in ADR-049, ADR-053, and ADR-054
- **Context:** A fresh clone had its hooks off. A commit went in although the gate had failed. The `stability` stage took 473 to 507 s of its 540 s, and in a fresh clone the fast `test` stage spent its 90 s on compiling and failed.
- **Decision:**
  1. A Claude Code session turns `.githooks` on when it starts, and every run of `scripts/verify.py` does so for other tools.
  2. `pre-commit` compares the tree of the commit with the last content that passed. If that is what lies in the folder but has not passed, it runs the fast gate. If the folder holds anything else, it refuses, because the gate would test something other than the commit.
  3. Compiling is a stage of its own in both tiers (`test-build`, `qa-build`), so that a time limit on tests measures tests. `stability` keeps all its tests, seeds, and years. The budgets at full size and the long history move to the stage `full-size`.
- **Consequences:** Git cannot turn on hooks in a clone by itself: until a session or the gate has run there, nothing is refused. Merges on GitHub are not checked by a machine, only by the procedure in `AGENTS.md` section 7. A commit of docs cost a fast gate until ADR-080.

## ADR-080: Less Time in the Gate, and One Way to Measure
- **Status:** Accepted (`#64` part B; the operator approved the plan); amends ADR-079
- **Context:** A commit of docs cost a full gate of 9 minutes. The fast gate took 55 s against a budget of 30 s, so its warning meant nothing. Agents wrote about 25 measuring programs of their own, and two gave wrong answers.
- **Decision:**
  1. The gate also remembers a hash of everything but Markdown. With `--if-changed` or `--tree`, stages whose hash passed are not run again; limits, boundaries, and doc budgets always are. Without these options every stage runs, so an independent check stays possible. The boundary `code-reads-no-docs` keeps the reason true.
  2. `sim`, `defs`, `runner`, and the six libraries that take the most time in tests compile with `opt-level = 1` in the dev profile. Overflow checks and debug assertions stay, and state hashes are the same. The tests that took 56 s take 15 s, so none moves to the full tier and the budget stays at 30 s. Optimizing every dependency would gain little more, and a cold `test-build` would take 329 s of its 300 s instead of 156 s.
  3. Each stage has a process group, which ends with it. A stage out of time says so, and still fails.
  4. `cli --measure` runs campaigns in parallel and prints JSON. Changed values of the AI, budget, and diplomacy rules pass the same checks as files. `scripts/compare.py` builds two commits and measures both with the `crates/cli` of the current folder, by the difference between equal seeds.
  5. The targets of ADR-064 lie in `crates/sim/tests/common/budget_targets.rs`, which the `stability` tests and `cli --measure` share. Both find the same misses in the same 80 campaigns.
- **Consequences:** The first build in a clone takes 45 s longer, and one after a change in `sim` about 2 s. Commits whose `sim` does not fit the current `crates/cli`, such as those before `#19`, cannot be compared. Values of other rules need a changed copy of the data directory.

## ADR-081: Checks That Find Problems Before the Operator Does
- **Status:** Accepted (`#64` part C; the operator approved the plan); amends ADR-079
- **Context:** `#19` passed every test. Then a day of a large war on Earth took 22 s, and within minutes the operator saw unrest of 60% and great powers that changed after a week. Two of five checks for the operator could not be done, a review criterion could not be met on any commit, and screenshots needed a patch each time.
- **Decision:**
  1. `crates/cli/tests/earth_war.rs` reaches a war of seven countries on 30 June 1836: the Ottoman Empire never answers, and rivals neither mind the risk of a war (`risk_of_war` 0) nor stay out of the quarrels of others (`crises.staying_out` 0). With the first number alone, the wars found were between two or three countries. A save from the eve of war and the campaign itself go on to 2 September and end equal. No day may take 12 s; the longest takes 4 s, and took 109 s before `#19` was repaired. The save stays in memory, because it has 40 MB. The test is in `crates/cli`, since `crates/sim` may not read a clock.
  2. `first_weeks.rs` in `crates/app` plays the opening of the operator, who took Ancona on 8 January, and lists the top bar and the great powers for 35 days. Figures may move only on the days when they are counted: unrest on the first of a month, others also on market days, and freight, readiness, and alerts always. The great powers are the same after the first wages. Undoing either repair of `#19` makes it fail.
  3. `capture_screens` draws the shell at 1440 by 900, as the app opens, and at 1280 by 720, its smallest window. It paints what egui hands to its renderer in plain code, so it needs neither a GPU nor a new dependency, and does not show the overlay of `F12`. It can start from any save.
  4. Both tests of `crates/app` are ignored by default. The stage `app-ignored` runs every ignored test there, so none is forgotten under a new name. It uses the dev profile: optimizing egui would take 4 minutes in a fresh clone to save half a minute.
  5. Section 9 of `AGENTS.md` asks for the first five weeks as a player, and for the button, key, or flag behind every step for the operator. A rubric has the value of each numeric criterion on the base commit before it is frozen.
- **Consequences:** The full gate takes about two and a half minutes longer, and the fast gate runs one small test more. What the first five weeks list depends on the opening, so work on a new feature has to put its own orders there.

## ADR-082: One Row for Each Group
- **Status:** Accepted (`#69`, the first part of `#61`; the operator approved mockups, groupings, and recommendations); amends ADR-073 item 2
- **Context:** On Earth after a year, `F3` listed 17,800 markets for Britain and 125,000 for World. Sorted by price, a frame took 30 ms for Britain and 390 ms for World, because the table looked its figures up while it sorted, in every frame. `F1` had grouped rows since ADR-073, with a table of its own.
- **Decision:**
  1. `F1` and `F3` share one table and one kind of group row (`ledgers/grouped.rs`). An opened group replaces the list, and buttons lead back. It does not open in place: the number columns of a group row would stay empty, and one good has 356 places.
  2. `F3` groups by good at first, or by place, or not at all. "Nothing" is the flat list of before, so every row can still be reached. `F2`, `F4`, `F5`, and `F6` follow with `#70`.
  3. A group row has a total in words, as in ADR-073 item 3, and figures of one place or good that it names, such as the dearest place. They exist already, so there is no new `Measure`, and I5 holds. A good is short in a place from the rise in price that also makes an alert (`DEAR`).
  4. A long list, its groups, and its order are worked out once for each snapshot and choice, and kept by `ledgers/kept.rs`. Maps of 200 places or fewer skip that. The same `Stamp` tells `F1` that its alerts are still those of today.
  5. A group stands out when the selected market belongs to it. A selected place marks its own group but no good, since every good is traded there.
  6. A group that has no rows left, for example after a change from World to the own country, gives way to the list of all groups.
- **Consequences:**
  - No list of `F1` or `F3` takes longer than before. At rest `F3` takes 0.8 to 0.9 ms in the container, sorted or not. The first frame of each new snapshot takes 2.5 to 6 ms.
  - The flat list of World sorted by a figure is the exception: 25 ms in that one frame, down from 390 ms in every frame.
  - The groups of World read 250,000 figures for each snapshot, shared out over threads: 5 ms instead of 10 ms.
  - Other tables still sort in every frame until they pass `list` to `Table`; `#70` does that for the long ones.
  - `capture_screens` also draws `F1-open`, `F3-open`, `F3-places`, and `F3-flat`.

## ADR-083: Groups for Companies, Buildings, Links, and People
- **Status:** Accepted (`#70`, the second part of `#61`; the operator approved the groupings); amends ADR-082; item 6 amended by ADR-085
- **Context:** `F2`, `F4`, `F5`, and `F6` still listed every row on Earth, sorted again in every frame. `F3` had the shared group rows since ADR-082, with a flow of its own around them.
- **Decision:**
  1. `F2` to `F6` share that flow (`ledgers/listing.rs`): rows of the scope, groups, the opened one, "Group by", and what is kept until the next snapshot. A screen only says what its rows, groups, and columns are.
  2. `F6` groups by profession or place, `F4` by type or place, and `F5` by mode. "Nothing" is the list of before. `F2` keeps one choice for each scope: a list for the own country, which has few companies, and industries for World.
  3. Enslaved people are a group of their own, as they are in every other list. Carriers have no industry, so they are the group "Freight".
  4. A group row counts in words what its screen is about: people and the hungry among them, idle buildings, crowded links, companies and their countries. Who is hungry and what is idle follow the same limits as the alerts, so both show the same totals. Nothing is called idle before the first week of work is over.
  5. The other figures belong to one row that the group names: the worst and best off, the building with the most workers, the fullest link, the most profitable company. There is no new `Measure`.
  6. No column is cut off at 1440 by 900 with the Inspector closed. For that, `F5` shortens long names of links and carriers, and `F4` long names of methods. The full name of a link or carrier shows on hover. At 1280 by 720 the lists of groups fit as well. Flat lists and opened groups can be wider there and scroll sideways, as before.
- **Consequences:**
  - At rest no list of the four screens takes longer than before, and sorted ones of `F4` to `F6` take 1.1 to 1.7 ms in the container instead of 1.4 to 4.8 ms.
  - Groups are summed in the first frame of each new snapshot. For World that frame takes up to 0.6 ms more than the flat list did by profession, and up to 7.2 ms in all by place.

## ADR-084: Scoped Per-Stage Gate Inputs, Dedicated Performance Tier, and Hook Hygiene
- **Status:** Accepted (operator pre-approved); amends ADR-049, ADR-053, ADR-054, ADR-079, ADR-080, and ADR-081
- **Context:** Claude Code sessions paid redundant multi-profile builds, full-simulation runs on docs-only or `crates/app`-only changes, and a 47.6 s feature-unification recompile when `cargo test -p app` followed `cargo test --workspace`. Wall-clock, memory, and frame-budget assertions were mixed with correctness checks inside `fast` and `full`.
- **Decision:**
  1. **Scoped per-stage `inputs` in `scripts/gate.json` and `scripts/verify.py`:** Each of the 12 stages declares explicit `inputs` (always including `Cargo.toml` and `Cargo.lock` for Rust stages, reflecting `ARCHITECTURE.md` inward dependencies). Under `--if-changed` or `--tree`, `verify.py` hashes each stage's `run`, `inputs`, and matching non-Markdown git tree entries (excluding `**/*.md`), skipping stages that match either `.git/gate-stage-<name>` or `origin/main` (fallback `main` only when `origin/main` does not exist) when it is an ancestor of `HEAD`. Static checks (`file_limits`, `boundaries`, `doc_budgets`) always run; bare invocations run every stage in the chosen tier unconditionally.
  2. **Stage cleanup & timeout:** Dropped the redundant `build` stage (`clippy --all-targets` + `test-build` cover compilation), tightened `-p` flags (`stability` -> `-p sim`, `full-size` -> `-p cli -p runner`), switched `app-ignored` and `perf-app` to `cargo test --workspace --bin app` (reusing `test-build`'s binary instead of a 47.6 s feature-unification recompile), and set `"timeout": 900` on `stability` so all 174 tests finish on 4-vCPU containers (173/174 passed at 540 s).
  3. **Dedicated `perf` tier (`python3 scripts/verify.py --perf`):** Moved wall-clock, memory, and benchmark checks into `perf-bench` (`tick`), `perf-cli` (`ten_years` 2 s check and full-size day/week budgets), `perf-runner` (`full_size` snapshot/history budgets and `long_history` 1.25 GB memory bound), and `perf-app` (`earth_map`/`earth_ledgers` `frame_budget` tests). Added `--test-threads=1` to `perf-cli`, `perf-runner`, and `perf-app` to eliminate benchmark self-contention without loosening thresholds. Kept all determinism, replay, save/load, figure-sum, search-equivalence, slot-retention, `earth_war`, frustum-culling/LOD, sort-order, and scroll-reset checks in `fast`/`full` (`app-ignored` uses `--skip frame_budget`).
  4. **`Cargo.toml` `[profile.dev.package]` trim:** Dropped `emath` and `ecolor` while keeping `sim`, `defs`, `runner`, `ron`, `egui`, `epaint`, and `ab_glyph` at `opt-level = 1`.
  5. **Claude Code hooks, critics, rules & `STATE.md` hygiene:** `stop_verify.py` exits immediately on clean trees and runs `verify.run_static_checks` without Cargo on docs-only turns atop code branches; `verifier_bash.py` and `verifier.md` allow `python3 scripts/verify.py [--perf] [--if-changed]`; `SKILL.md` uses `--fast --if-changed` mid-loop, runs full once when critics pass, and restricts `scripts/compare.py <base>` to balance/outcome numeric criteria; `.claude/rules/tests.md` documents when to run `--perf` and sends macOS Metal `<= 8.3 ms` (`F12`) checks to `awaiting_operator`. Moved the 9 `#50`-owned open-problem rows from `docs/STATE.md` to GitHub issue `#50` (comment `#8257279966`).
- **Measured timings (Linux 4-vCPU Intel Xeon @ 2.30 GHz):**
  - `[profile.dev.package]` (9 overrides): cold `test-build` `286.48 s`, warm `cargo test --workspace` `33.34 s` / `33.42 s` (`app`: `15.65 s` / `15.69 s`), `cargo test -p app frame_budget` `57.00 s` (`47.61 s` recompile + `9.22 s` tests; ledgers `3.50–10.11 ms`, map p95 `24.50 ms`).
  - `[profile.dev.package]` (4 overrides, no UI crates): incremental rebuild `167.29 s`, warm test `63.09 s` / `56.87 s` (`app`: `42.98 s` / `39.13 s`), `perf-app` `14.91 s` (`0.40 s` compile + `14.37 s` tests; ledgers `6.75–36.91 ms`, map p95 `34.27 ms`).
  - `[profile.dev.package]` (7 overrides, dropped `emath`/`ecolor`, kept): incremental rebuild `51.96 s`, warm test `34.30 s` / `33.67 s` (`app`: `16.06 s` / `15.97 s`), `perf-app` `11.53 s` (`0.38 s` compile + `11.00 s` tests; ledgers `3.71–17.83 ms`, map p95 `60.30 ms`).
  - Bare `--fast`: `fmt` `1.5 s`, `clippy` `47.1 s` (after `Cargo.toml` edit), `test-build` `0.6 s`, `test` `33.9 s`, total `83.71 s` (exit `0`, non-fatal `slow` advisory vs `30 s` budget).
  - Bare `--perf`: `perf-bench` `16.6 s` (cold `qa` compile `108.4 s`), `perf-cli` `20.9 s` (`--test-threads=1` dropped median full-size week from `2.349 s` to `2.185 s`, quiet day `1.64 ms`), `perf-runner` `138.5 s` (includes first `qa` compile of `runner` + tests), `perf-app` `13.8 s`; total `190.50 s` (exit `0`).
  - Full (`--if-changed`): `fmt`/`clippy`/`test-build`/`test` skipped `(cached)`, `qa-build` `19.0 s`, `stability` `~550 s` (passed with `timeout: 900`), `full-size` `190.7 s`, `app-ignored` `275.4 s` (exit `0`).
- **Consequences:** Zero changes to `crates/defs`, `crates/sim`, `data/`, save formats, or 1-year Earth state/data hashes. Docs-only PRs run 0 Cargo stages; `crates/app`-only PRs skip `qa-build`, `stability`, `full-size`, `perf-bench`, `perf-cli`, and `perf-runner`.

## ADR-085: One Look for All Screens
- **Status:** Accepted (`#71`, the last part of `#61`; the operator approved the mockups of 31 Dec 2026); amends ADR-083 item 6
- **Context:** The top bar took four rows at 1280 by 720, the designer of `F9` ran into Saved designs, long sides of a war ran into their score on `F10` Concert, and the same thing had several names, colors, and widths.
- **Decision:**
  1. The top bar has two rows in every window from `MIN_WINDOW_SIZE` up. Its large numbers have three digits and `k`, `M`, or `bn` (`view.short_number`); the Inspector gives them in full. Lens and zoom sit on the map.
  2. `F9` has the designer beside saved designs and yards, and the fleets below in full width. A store is amber only when it would run out within a week.
  3. A side of three or more countries is "Russia and 5 others" in a title. Two carriers of a link are "Britain +1"; the pointer shows all names. Single links on `F5` have no Surcharge column: the Inspector tells it as a part of the cost.
  4. Words: "Place", never "Node"; one capital in labels, while names from `data/` keep theirs; "Needs" for what is missing; "Ordered" or "→ what it becomes" for an order that waits for the next day.
  5. Colors: blue opens the Inspector, amber is for warnings and selection. A law in force is white. An opened group starts with "⏵", and every way back with "⏴".
  6. A kind of column has one width in every table (`ledgers/table/widths.rs`). Only names get narrower or are shortened, never numbers.
- **Consequences:** `capture_screens` fails when texts of a panel cover each other, in both windows, and when a column is cut off or a number is shortened at 1440 by 900. At 1280 by 720 full lists still scroll sideways. No change to rules, `data/`, saves, or hashes.

## ADR-086: Figures That Say Nothing Yet
- **Status:** Accepted (`#75`)
- **Context:** Some figures have a value that says nothing about the world. On 1 January nobody has worked yet, so 96% to 98% of all workers seemed to have no living. On Earth 64% of all markets have neither supply nor demand after two weeks, and showed the base price as if they traded; `F3` even named such places as the dearest. After a bankruptcy `F8` gave the rate of lenders who lend nothing. The snapshot is right in each case: these are the terms the rules start from, so `crates/sim` keeps them.
- **Decision:**
  1. `Facts::blank` in `crates/app` is the one place that knows such figures. Every number on a screen goes through it (`View::number`), as do sorting and the Inspector, which gives the reason.
  2. Who has a living, and from what, is "–" until the first market on day 7.
  3. A good is untraded at a place where nobody offered and nobody wanted it last week. Its price says "untraded" and opens what the price would start from. Such a market is sorted last, is never the dearest or cheapest of its group, and is gray on the Price lens. A good that somebody wants has a price, even if nobody sells it.
  4. A state is without credit under the same two conditions as in `sim::economy::has_credit`: for some years after a bankruptcy, whose date comes from the event log, and while it owes too many years of revenue. `F8` then says until when or why instead of a rate, and "Borrow", which would be refused, is disabled. A bankruptcy also stands beside the numbers at the top of `F8`, since the bonds are far below.
  5. The savings of people have one term for both excises. It opens the rate that took the larger part, by what they spent on needs and on comforts.
  6. "Give in" is offered in a war to whoever led either side, as long as the other side demands something, as in the rules.
- **Consequences:**
  - On 1 January every price on `F3` is "untraded", because no market was held.
  - Sorting by price looks up supply and demand as well, which doubled the first frame of a day for the flat list of World. Several threads now read what long lists are sorted by, so that frame takes 29 ms by price instead of 21 to 25 ms, and 14 ms by other columns.
  - No change to rules, `data/`, saves, or hashes.

## ADR-087: Transit-Pact Market-Day Optimization, Weekly/Monthly Scan Removal, and Pacer Catch-Up
- **Status:** Accepted (`#77`); amends ADR-053
- **Context:** Full-Earth market days took `2.049 s` on the synthetic 2,500-node / 6,000-link world (and `3.912 s` with 150 bidirectional transit pacts), 1-year Earth `cli --years 1 --seed 42` took `149.340 s` (83.3% inside `ai::monthly`), `Pacer::ticked` dropped overrun lag (`due = (due + wait).max(now)`), and `Cargo.toml` carried an unused `rand` workspace dependency. All optimizations had to preserve every `crates/sim` purity invariant (no `HashMap`/`HashSet`, no threads, no clock/I/O, no cross-week route caching) and produce bit-identical 1-year Earth hashes.
- **Decision:**
  1. **Bounded pacer catch-up & manifest cleanup (`a32121c`, `087150d`):** Removed unused `rand` from `Cargo.toml` (zero manifest warnings). Updated `Pacer::ticked` (`crates/runner/src/pacing.rs`) to retain up to `CATCH_UP_DAYS = 6` intervals of lag (`wait * (CATCH_UP_DAYS - 1)` capped at `MAX_CATCH_UP = 2 s`), added `behind: bool` (cleared by `set_speed`/`toggle_pause`) so `outruns_ui()` skips unread snapshots while catching up without starving UI frames, and added deterministic unit tests covering catch-up, `outruns_ui()`, `X3` stall capping, and the `X1` `MAX_CATCH_UP` cap. Added `full_size/weekly_150_transit_pacts` (50 countries × 3 bidirectional `Pact::Transit`) to `crates/sim/benches/tick.rs`.
  2. **Monthly AI `Roster` reuse (`67e6d54`):** Built `Roster::new(state)` once per `ai::monthly`, added `Roster::building_at` and `command::method_for`, short-circuited `prospects::has_room` on outputs/inputs before scanning `roster.pops[node]`, and made `is_under_way` O(1) for `Some(node)`.
  3. **Freight data structures, caches, and search layout (`5d02bc8`, `07c93de`, `cc793f9`, `087150d`):**
     - `frontier.rs`: indexed 4-ary SoA min-heap (`keys`/`places`/`pos`, `cost_key` matching `f64::total_cmp`), short-circuit key comparisons, slice-loaded 4-child `min_child` shared with `calls.rs` and `calls/top.rs`, and specialized `pop()`.
     - `calls.rs` + `calls/top.rs`: per-good 4-ary heaps with 4-byte `Place` IDs, Floyd bottom-up `finish_init()`, and an indexed `TopHeap` across unique goods.
     - `standing.rs`: compact per-good `Standing::for_origins` omitting inactive origins and unused slot 0, packed `NodeInfo { first, holder }`, `MAY_LEAVE_BIT` encoded in `slot`, hot 4-byte `meta: Vec<u32>` (`Standing::meta(place)`), cold `origin: Vec<Party>`, and CSR `entering_zero`.
     - `search/mod.rs` + `search/repair.rs`: split `search.rs` cleanly under 300 lines; packed 16-byte `TreeLinks` intrusive doubly-linked child list; root-only detach and bulk clear in `forget`; deferred `Label` loads on `may_leave` in `look_around`; hoisted `limit`, `has_barred`, `slot_row`, and toll-preserving `go_on` fast paths using `Borders::is_treaty_port` and `Network::domestic_exits`; removed `Cargo`/`cargo`/`travel` indirection.
     - `network.rs`, `terms.rs`, `outlook.rs`, `diplomacy/access.rs`, `passage.rs`, `booking.rs`, `state/freight.rs`: cached `is_sea`/`berth_capacity`/`dues`, dense `barred` + flat per-good `duty_rates`, transposed `[good][node]` `Outlook` + `can_want`, reused `Passage::plan_into` on `Desk`, empty-depot scan skip, and wrap-aware fixed-7-day `Traffic::busiest_week`.
  4. **Weekly non-freight & monthly O(N²) scan removal (`71a8b72`):** Single-pass `government::research::accrue` using exact `total + (total * share - total)` matching `Sum::scale`; single-pass `market::clear` demand/class buckets and two-pass `market::ration`; `BTreeMap::range_mut` in `settlement::pay_producers`; sorted `Vec<Payer>` + reused buffers in `orders::funds::limit_to_funds`; `economy::local_wage_with` via `Roster::of_trade` in `prospects`; and early governor filtering in `ai/industry.rs::new_methods`.
- **Rejected experiments:**
  - *Batch outdated-link invalidation in `Suppliers::route`:* drifted 1-year Earth state hash to `84287ee5527a1e0bfdea8f955b13eb88ff57319a0303bd93dfb1748c26d6b071` (tariff tie-breaks) and slowed `cli --years 1` to `49.654 s`; reverted.
  - *Exact early-stop `Search::go_on_until` replacing `AT_ONCE = 256`:* drifted 1-year Earth state hash to `1b8de828ccf3c66857ce15380d2a05e412dc7ac0d97a7d644fcd58bf54e0167d` and slowed `cli --years 1` to `56.405 s`; reverted.
- **Measured before/after (Linux 4-vCPU Intel Xeon @ 2.30 GHz):**
  | benchmark | base (`3db8d9c`) | final (`71a8b72`) | change |
  |---|---|---|---|
  | `full_size/weekly` (`qa`, Criterion) | `2.0493 s` `[1.9986, 2.1101]` | `1.3838 s` `[1.3711, 1.3989]` *(clean re-run, 0 outliers)* | `-32.5%` (1.48×) |
  | `full_size/weekly_150_transit_pacts` (`qa`, Criterion) | `3.9116 s` `[3.7609, 4.0998]` | `2.5392 s` `[2.5060, 2.5750]` *(0 outliers, median `2.5399 s`)* | `-35.1%` (1.54×) |
  | `perf-cli` (`ten_years --ignored --test-threads=1`) | `1.521 ms` quiet / `2.031 s` week | `1.533 ms` quiet / `1.386 s` week | `-31.8%` week |
  | `cli --years 1 --seed 42` (`release`) | `149.340 s` (2 days/s) | `41.030 s` (9 days/s; `39.823 s` prior run) | `-72.5%` (`-73.3%`, 3.6–3.8×) |
  - Progression on `cli --years 1 --seed 42`: `149.340 s` (`3db8d9c`) → `56.248 s` (`67e6d54`) → `47.776 s` (`5d02bc8`) → `44.624–47.942 s` (`07c93de`) → `39.823–41.030 s` (`71a8b72`).
  - Note: the initial sequential `full_size/weekly` run inside `task-716` had 1 mild high outlier (`1.4503 s` `[1.3986, 1.5175]`, median `1.4319 s`); the immediate re-run (`task-720`) reported `1.3838 s` `[1.3711, 1.3989]` with 0 outliers. `087150d` only moved `min_child` verbatim (`#[inline(always)]`) and added an `X1` stall unit test.
- **Consequences:**
  - Unchanged 1-year Earth CLI hashes (`cargo run --release -p cli -- --years 1 --seed 42`): state `c75e355e63da3de8a785a6f595d5d46b44506eafc5e6180bd1cfdcfc3b8b8c5e`, data `c42f9dcc982ef8af502f8feac36cec4ebb431c16c72dc48157683a2a82637620`.
  - No save-format, `data/`, `crates/defs`, or `crates/app` changes; zero cross-week route caching; `Pacer::ticked` absorbs slow market-day overruns across quiet days without starving UI frames.

## ADR-088: Rivals Act by the Seed, a Usual Reserve Is No Glut, and Trade Pacts Allow Crises
- **Status:** Accepted (`#79`; the operator approved the reserve of half a week and normal prices of 90% on 31 Dec 2026); amends ADR-006 item 2, ADR-020 item 1, ADR-044 item 4, ADR-053, ADR-063 item 1, and ADR-077; what sellers keep on Earth amended by ADR-091
- **Context:** Three faults that `#50` would otherwise have tuned `data/` around.
  - Rivals looked for treaties in fixed months and made demands as soon as a score allowed it, so every seed had the same first crisis on the same day.
  - Sellers stock two weeks of what a market uses in one (ADR-053), and the price of ADR-006 took all of it for a glut: `1 - 0.75 * 1/2` = 62.5% of the normal price in a market that lacks nothing.
  - On Earth nearly everyone trades with everyone, and 10 points of relations for each trade pact kept every threat below zero for five years.
- **Decision:**
  1. **When, not whether:** each month a country looks for treaties, and faces each tempting target, by a chance of one in `proposal_months`, drawn from the `ChaCha8Rng` in the state. The most tempting target comes first. Scores stay free of chance, as ADR-075 wants, so the player can still read them.
  2. **Usual reserve:** half of what sellers stock beyond this week, `demand * (stock_weeks - 1) / 2`, does not weigh on the price. That is half a week, which is there on average as it sells and comes back. The constants 0.75 and 0.5 of ADR-006 stay. Freight asks for that much more at a price.
  3. **Normal prices** are 90% of base prices instead of 80%, because that is where markets now settle.
  4. **Wages:** the reference wage buys all needs one and a quarter times at normal prices, which is what it bought at 80%. It had been tied to base prices, so item 3 alone took 11% off every real wage.
  5. **Trade pacts** give 2 points of relations instead of 10. The lower tariffs they bring count on their own.
- **Rejected:**
  - *Ignoring a full week* with normal prices of 95%, which the operator had approved first: 9 of 80 campaigns missed a budget target (0.93: 14, 0.97: 5, and 1.0: 18, of 40), and Le Havre traded with the country it had left, since prices were the same between one and two weeks of stock.
  - *Weighing the reserve by half:* 3 misses at 90%, 22 at 95%.
  - *Stocks of 1.5 or 1 week* and the old price: still 82% and 83% of normal prices, and short of goods in up to 20% of sales.
  - *Items 2 and 3 without 4:* over 20 idle campaigns of 78 years the French grew 4% less and the Prussians 9%, four seeds fell below the target of 2.2 times the French of 1836, and in one of 40 money piled up with landowners who spent none of it until prices were a tenth of the base.
  - *Trade pacts of 5 points:* first crisis on Earth in June 1839. With 10 there was none in five years even with item 1.
- **Measured:** `scripts/compare.py 093cc5e 6d16da9`.
  | small map, 78 years, Britain, France, and Prussia idle in turn, 60 seeds each | before | after |
  |---|---|---|
  | dates of the first crisis among 20 seeds (among 60) | 1 (1) | 7 (11), Sep 1840 to Oct 1841 |
  | crises in a campaign, by who is idle | 28, 16, 16 | 25.4, 14.8, 14.8 |
  | prices paid, share of base, 1906–1914 | 0.72–0.83 | 0.81–0.92 |
  | campaigns that miss a budget target, of 180 | 5 | 2 |

  | Earth, nobody played, 1836–1840, 20 seeds | before | after |
  |---|---|---|
  | first crisis | none before 1841 | Sep 1836 to Sep 1838, on 9 different dates |
  | crises in a campaign | 0 | 7.9 (6 to 10), at most 3 on one day |
  | wars, bankruptcies | 0, 0 | 0, 0 |

  | small map, nobody played, 20 years, 3 seeds, weighted by sales | before | after |
  |---|---|---|
  | median price, share of normal | 0.79 | 0.96 |
  | sales at 60% to 80% of normal | 41% | 25% |
  | sales whose price moved by over 20% of normal in a week | 3.3% | 2.0% |
  | sales in markets with less than a week of supply | 13.0% | 14.8% |
- **Consequences:**
  - New 1-year Earth CLI hashes (`cargo run --release -p cli -- --years 1 --seed 42`), changed on purpose: state `f291ca1a986599f447fd2f50faeb0f35f1690875a19e6cef524a240d778aeca6`, data `9eb1f52de8aa2f6ffc4cf4ee41f58e30b795ea2fa8c5b31745a55de27bd22632`. A repeat and a replay give the same.
  - Rivals build a little later on the small map (5.0 instead of 6.6 new levels in Prussia after eight years, with bold rivals), and as much or more by 1914.
  - The first five weeks of Britain on Earth have the same jumps on the same days as before. State wages are higher, so it loses £15k to £18k a week instead of £13k to £16k, and unrest at its first count on 1 February is 19.5% instead of 25.4%.
  - `earth_war` sets `proposal_months` to 1: rivals who wait for a chance had no large war within the year.
  - No shape of `State` or `Defs` changed, so saves stay at version 14. A campaign that was saved with normal prices of 80% keeps that number and its wages. Its price level then drifts up until money is scarce, and its people grow 6% to 16% less by 1914 (40 seeds). Nobody has one yet: there is no screen to save on.
  - The Inspector's line on demand and supply shows no effect while stock is within the reserve.

## ADR-089: Armies of 1836 From a Table of Sourced Head Counts
- **Status:** Accepted (operator approval 1 January 2027, issue #80). Replaces the rounded forces of ADR-075. Starting debts moved to #86, deeper armies to #87, deeper navies to #88.
- **Context:** Forces were rounded from common knowledge. Japan and Spain had nearly the same score, so Spain became a great power in Japan's place on 29 January 1836 in 20 of 20 seeds, and Prussia was 12th.
- **Decision:**
  1. **Raw figures stay:** `scripts/earth/sources/forces_1836.csv` keeps men and ships by country, year, and source, in the units of the source. `README.md` beside it has the links, and which figures were only read in the summary of a search.
  2. **Armies follow from it** by the scale of the population, 56,000 men with a battery and 50,000 without. The generator refuses a country that is off by more than half an army. The United States and Brazil are named exceptions: they get one army although theirs were smaller than half of one, which the operator accepted so that both can defend themselves. The Dutch army of the East Indies has no figure, so it is not checked.
  3. **Judgment calls:** Prussia counts the first call of its Landwehr as standing. With its 134,000 regulars alone it would not be a great power. Russia counts the mean of 1835 to 1837, since 1836 alone is a spike. Armies without a modern train of field guns are infantry alone, which has three tenths of the power.
  4. **Ships are judgment calls within the sources,** about one for three ships of the line fit for sea. Sources count too differently for a rule, and eight fleets have no figure.
- **Rejected:** *Seven great powers,* which would have avoided a close eighth place, but ADR-075 wants eight. *Egypt with two armies:* eighth place changed hands from 30 January.
- **Measured:** the scratch probe, 20 seeds, first 35 days: the great powers are Britain, Qing China, Russia, France, Austria, the Ottoman Empire, Prussia, and Egypt, without a change. All seeds gave the same numbers in those weeks, so they count as one sample. Japan is 12th. The closest that the ninth comes to Egypt is 0.08 points, and 0.05 with the yards of ADR-090.
- **Consequences:** New 1-year Earth CLI hashes, changed on purpose: state `2085400ca2095bb72de005f69531260af74a0e268443c472d45cd430472203b4`, data `c83e0f488edc969417fc1cb0a6c2918b48c5874ef726e926fde4607aac4bbe10`. Saves keep their own definitions, so none changes.

## ADR-090: Workers for the Yards of 1836
- **Status:** Accepted (operator approval 1 January 2027, issue #80).
- **Context:** Shipyards had 5% and arsenals 7% of their staff in the first week. Every building at a node gets the same share of each trade it wants, and yard towns had up to ten times more jobs for artisans than artisans: Berlin 2,664 for 277. Artisans elsewhere had no work.
- **Decision** (`scripts/earth/yards.py`):
  1. **Workshops for everyday goods move,** about 400 levels, from towns with a yard to towns of the same country without one, until 60% of the jobs for artisans and laborers in the yard town can be filled, or none is left to move. Famous places keep theirs, and ironworks and the like stay beside their mines.
  2. **Arsenals start with one level.** All of them together need far fewer hands than they had jobs.
  3. **Muskets are forged with charcoal:** `musket_smithing` takes 4 iron and 10 timber instead of 8 iron, 6 timber, and 4 coal. Halving the iron is tuning, without a source.
- **Rejected:** *Moving ironworks too,* and *moving workshops without item 3:* arsenals and shipyards ran out of coal and iron after three months, and armies got 75% to 84% of their arms after a year.
- **Measured:** the scratch probe on Earth. Before is the data of ADR-088. Staffing in the first five weeks was the same in all 20 seeds, so they count as one sample.
  | | before | after |
  |---|---|---|
  | shipyards, day 7, day 35 (20 seeds) | 5%, 6% | 17%, 20% |
  | arsenals, day 7, day 35 (20 seeds) | 7%, 8% | 20%, 15% |
  | shipyards, after a year (seeds 3, 7, 42; before: 7, 42) | 8%, 9% | 23% to 28% |
  | arsenals, after a year (same seeds) | 4% | 4% |
  | arms that armies get, after a year (seeds 7, 42) | 89%, 89% | 95%, 90% |
- **Consequences:**
  - Arsenals fall back to 4%, since there are more of them than armies need. Employment in cities stays low, which is for #81.
  - Shipyards now lack materials at times: they get about 70% after a year, and got all while they stood nearly empty.
  - New 1-year Earth CLI hashes, changed on purpose: state `edce2f7bf9a6e490691cf465d33c0660c61eb01b23f0f5f17a2ac810c87e9abc`, data `360fcaf753bf673021b5269d454203492fe53554fe8944ae7f5ac60045eb3c4d`. A replay gives the same.
  - The test of column widths asks for "Expand" only in lists of our own buildings. The list of the world starts with the first places in the alphabet, which are all foreign now.

## ADR-091: Work, Living Standards, and the End of Bondage, by Approved Averages
- **Status:** Accepted (operator approval 1 January 2027, issue #81: targets, sources, and both rules first, then items 2 and 3 of the decision in their present form). Replaces the targets of ADR-055 for people without a living from 1906 on and for growth, those of ADR-058 for the land and for transport from 1906 on, and item 9 of ADR-059. Amends ADR-088: on Earth sellers keep three quarters of a week beyond a week's sales instead of a whole one.
- **Context:** Britain had 28–33% of its workers in industry by 1914 against 42% in the census of 1911, and unrest of 20% on 1 February 1836, since stores opened empty. In countries that nobody plays, serfdom and slavery ended on the first New Year on which their opponents outweighed their supporters. On Earth, industry shrank in several countries: one powder mill served the world, and the sulfur of Naples reached no foreign port, so coal mines ran out of explosives.
- **Decision:**
  1. **Averages:** targets for 1906 to 1913 hold for the average of 20 seeds (ADR-064), with Britain, France, and Prussia idle in turn. Targets for the years until 1845, needs met, debts, and emigrants still bind every seed. `crates/sim/tests/common/living_targets.rs` holds them, for the tests and `cli --measure`.
  2. **Transport from 1906 on** keeps the bounds of ADR-058 and is judged the same way. Six of 20 seeds missed it by up to 1.4 points. About 35 tunings did not mend that without missing another target.
  3. **Stores open with what sellers keep** beyond a week's sales: `stock_weeks` less one. That is a week on the small map and three quarters on Earth. After a full week, stores on Earth had room for a fifth of a week's work, wages came from ports alone, and the Netherlands replaced Egypt as a great power from 8 to 15 January.
  4. **Abolition by chance:** each New Year, a country that nobody plays ends serfdom or slavery with a chance of 2% for each point by which opponents outweigh supporters, drawn from the generator in the state. The 2% is in `ai.ron` since save v15 (ADR-092).
- **Targets from 1906 to 1913, and what was measured** (60 seeds; each cell: Britain, France, Prussia with Britain idle):
  | | Target | Before | After |
  |---|---|---|---|
  | On the land | ≤ 24%, –, ≤ 38%, and below 1836–45 | 23%, 35%, 40% | 19%, 29%, 33% |
  | In industry | ≥ 38%, ≥ 30%, ≥ 22% | 33%, 28%, 19% | 50%, 38%, 26% |
  | In transport | 2.5–7%, 2–9%, 2.5–9% | 3.7%, 3.5%, 4.3% | 4.1%, 5.3%, 6.9% |
  | Without a living | ≤ 8% | 7.1%, 2.7%, 0.7% | 1.6%, 0.8%, 0.2% |
  | Living standard of 1836–45 kept | ≥ 90% | 91%, 85%, 93% | 108%, 97%, 97% |
  | People in 1914 for each in 1836 (20 seeds) | ≥ 1.2, 1.2 (was 2.2), 1.5 (was 1.75) | – | 1.33, 1.92, 1.66 |
  - An idle France or Prussia loses provinces. It needs at most 45% on the land, 15% in industry, at most 12% without a living, and 85% of its living standard. Measured: France 41%, 28%, 6%, and 87%; Prussia 43%, 21%, 9%, and 91%. Of the nine pairs of an idle country and a country measured, one met every target before, and all do now. Single campaigns still miss: 143 of 180, against 180 before.
- **Targets on Earth, and what was measured** (seeds 0–7, three years):
  | | Target | Before | After |
  |---|---|---|---|
  | Unrest of Britain on 1 February (seed 42) | ≤ 5% | 20.2% | 2.7% |
  | Most that a living standard falls in a week of January or February | ≤ 1 point, from the first count on | – | met (4 seeds) |
  | Industry in the third year for each in the first, lowest great powers on average | ≥ 90% | United States 62%, France 72%, Britain 91% | Russia 93% (7 of 8 seeds, see below), Austria 103%, United States 119% |
  | Arms that armies get | ≥ 90% | 93% | 99% |
  | Laws on serfdom and slavery that end, of 33 | ≤ 6 on average | 33 | 3.4 (1–7) |
- **Data, small map:** steam threshing takes 500 farmers instead of 900 for 140 grain instead of 95; 4,900 plots in Paris (5,490) and 4,500 in Berlin (5,680); three quarters of profits are invested (half); comforts half as large again; 31 births for 1,000 people a year (35). `budget.ron` is new there: treasuries move twice as fast towards their goal, which keeps debts within ADR-064. All of this is tuning.
- **Data, Earth** (`scripts/earth/`):
  - Landmarks work by the method that their list names. The rules for other towns had overwritten some, such as the powder mill of Berlin.
  - Seven towns get powder mills and Budapest saltpeter. Naples, Valparaiso, London, and St. Petersburg get sea lanes that carry sulfur, nitrates, and grain.
  - Inland waterways and roads join what was cut apart inside Austria, Prussia, and Russia.
  - Ukraine and central Russia lose their ore mines but for one at Lipetsk. 47 mines stood against smelters that use little more than one, and hired only to fill their own stores, so that Russia kept 88% of its first year's industry.
- **Sources.** All were read in the summary of a search only, not in full:
  - Britain: agriculture [22% in 1840](https://www.bancaditalia.it/pubblicazioni/altri-atti-seminari/2005/CRAFTS_22_03_2005.pdf) or [25% in 1841](https://researchonline.lse.ac.uk/id/eprint/22368/1/wp67.pdf); [11.4%, and industry 42.1%, in 1911](https://pure.coventry.ac.uk/ws/files/43191990/Binder6.pdf), perhaps for the whole United Kingdom.
  - France: agriculture [50% in 1870 and 40% in 1913](https://publications.banque-france.fr/sites/default/files/medias/documents/rdb47-en.pdf). No figure for industry was found. Growth from 30 to 40 million comes from a blog only.
  - Prussia: agriculture [54.6% in 1849](https://www.nber.org/system/files/chapters/c7434/c7434.pdf); 35%, and industry 40%, in 1907, from [German History in Documents and Images](https://germanhistorydocs.org). Both are for all of Germany.
  - Real wages: [Feinstein 1998](https://econpapers.repec.org/RePEc:cup:jechis:v:58:y:1998:i:03:p:625-658_02), [Allen 2001](http://piketty.pse.ens.fr/files/Allen2001.pdf).
  - Abolition: Austria 1848, Russia 1861, Dutch West Indies 1863, United States 1865, Cuba 1886, Brazil 1888 (Wikipedia).
  - Sulfur, nitrates, and powder: [Sicily](https://en.wikipedia.org/wiki/Sulphur_Crisis_of_1840), [Waltham Abbey in Essex](https://en.wikipedia.org/wiki/Waltham_Abbey_Royal_Gunpowder_Mills), [Okhta in St. Petersburg](https://encspb.ru/object/2803999987), du Pont on the Brandywine near Wilmington (landmark 221 of the American Society of Mechanical Engineers), [Hungarian saltpeter](https://www.zobodat.at/pdf/JbGeolReichsanst_001_0324-0342.pdf); nitrate of Peru was exported from 1830 on.
  - Russia: [Volga to Neva](https://en.wikipedia.org/wiki/Vyshny_Volochyok_Waterway), [charcoal in the Urals](https://en.wikipedia.org/wiki/History_of_metallurgy_in_the_Urals), [Krivoy Rog from 1881](https://en.wikipedia.org/wiki/Alexander_Pol), [Yuzovka from 1872](https://en.wikipedia.org/wiki/Donetsk_Metallurgical_Plant).
  - **Without a source, by judgment:** the chance of 2% for each point; powder mills at Versailles, Ghent, Bautzen, and Vienna, and the size of all seven; the canals of Prussia and the Danube, the Kama, the roads Moscow–Kharkov, Moscow–Warsaw, and Kiev–Odessa, and the way into Siberia; the sea lanes London–St. Petersburg and Valparaiso–Liverpool and all of those from Naples but to London; the mine at Lipetsk.
- **Rejected:** *Fixed dates for abolition* contradict D6. *A full week in the stores of Earth with larger stores* kept Egypt among the great powers, but Russia kept only 83% of its industry. *Mills, ports, or looms for Egypt, and fewer works in the Dutch Indies:* no more than a tie on 8 January. *More ironworks or workshops in Russia:* no effect.
- **The first five weeks as Britain** (`first_five_weeks`, seed 42):
  - **Living standard 10.0, 2.3, 7.0, 7.7, 7.8:** the start assumes that all basic needs are met. The first market, on 8 January, sells only what was made on the spot, since no freight has run. People have the money, and a week later goods have come. It was 1.6 on 8 January before. The target for weekly falls counts from this first figure on.
  - **Prices +1.2%, +12.0%, +18.3%, +21.0%, +22.6%:** comforts that few or no works in Britain make, such as silk, tobacco, and furniture, climb towards their highest price, each by about the same.
  - **Treasury £579k to £494k:** £13k to £19k less each week. Officials and soldiers cost about £14k each and public works £6–7k in wages, against about £24k from taxes, dues, and tariffs.
  - **Unrest 2.7%** on 1 February, the first count, against 20.2% before.
- **Consequences:**
  - The target for unrest is for the player's country. On 1 February Austria, Russia, and the United States have 31%, 36%, and 12%, of which 26, 30, and 10 points are a grievance about serfdom and slavery that stands from the first day.
  - Where serfdom ends, works find hands at once: in seed 4 Russia ends it on 1 January 1837, and 37% of its workers have a job 15 months later instead of 17%. History was slower.
  - `cli --measure` reports what people live on, arms, and laws on bondage, and `scripts/compare.py` compares them.
  - Three quarters of a week in store also means that prices on Earth ignore three eighths of a week of stock instead of half a week (ADR-088).
  - New 1-year Earth CLI hashes, changed on purpose: state `32e19cfd5c16a1f30970c73ca1347dfcd2534e43800a36b992054c246ff3163b`, data `8c30e2273cb02d8c31dbe244d8fa579e7e91f982d44eeb839b640d4263ab4547`. A repeat gives the same. No change to the save format.

## ADR-092: Debts of 1836, a Tenth of What the Sources Give (Save v15)
- **Status:** Accepted (operator approval 1 January 2027, issue #86: a tenth, save version 15, and lenders by source). Replaces the debt-free start of ADR-061 and item 3 of ADR-066 for 14 countries; starting averages and the debts shown on the first day amended by ADR-094
- **Context:** Every country started without debt. Income in the game is about right: Britain takes in £1.09M in 1836, and a fiftieth of its historical £52.9M is £1.06M. But it spends more than that from the first week, while the real Britain paid £29.2M of it as interest. Lenders also ask a quarter of a point more for each year of revenue owed (ADR-062). With all 14.9 years of its debt Britain would pay 6.7%, which is all of its revenue, and Spain went bankrupt within the year.
- **Decision:**
  1. **A tenth** of historical debt over historical revenue, times the revenue that the game measures in 1836. `scripts/earth/debts.py` holds the share and the measured revenues, and `scripts/earth/sources/debts_1836.csv` the raw figures. The starting treasury suggests about twice the real revenue, so nothing is computed from it.
  2. **Lenders follow the source:** owners in a country hold what Fenn says was raised there, and owners at home the rest. Loans without an amount, such as that of the Two Sicilies in Paris, count as held at home.
  3. **No money moves on the first day,** so I6 holds: lenders start with a claim and not with less savings. Interest is what lenders would ask on that day, so the scenario names only the lender and the pounds.
  4. **Save version 15** adds `CountryDef::debts` and `AiDef::reforms`. Version 14 loads without starting debts, with the debts that its countries have by then, and with the 2% of ADR-091, which was a constant until now. The state has the same shape. `save_v15.bin` joins the fixtures that must never be regenerated.
- **Beyond the table of the issue:** Fenn also has a total debt and a revenue for Denmark, Portugal, Mexico, Brazil, and Chile, so they start with debts too. `use` in the table switches one off. Left out, with their figures in the table: New Granada and Venezuela (the division of Colombia's loans was only proposed), Ecuador, Greece, Belgium, Argentina, and Central America (no total debt or no revenue), and the United States, which owed nothing.
- **Judgment calls:** Spanish loans "from France and England" are split in halves, and so are the arrears on them. The Russian metallics count as British, since Fenn names London alone. Five dollars are a pound, as Fenn has it for New Granada. Peru's debt counts for Peru-Bolivia.
- **Debts at the start** (pounds of the game):
  | | Years of revenue | At home | Britain | France | Netherlands |
  |---|---|---|---|---|---|
  | Britain | 1.49 | 1,626,140 | | | |
  | France | 0.45 | 121,220 | | | |
  | Prussia | 0.36 | 29,230 | 4,410 | | |
  | Austria | 0.55 | 85,220 | 4,000 | | |
  | Russia | 0.31 | 41,570 | 25,310 | | |
  | Spain | 3.54 | 338,070 | 31,080 | 70,300 | 10,690 |
  | Portugal | 0.89 | 19,150 | 21,350 | | |
  | Netherlands | 2.56 | 295,130 | 1,620 | | |
  | Two Sicilies | 0.61 | 33,410 | 4,770 | | |
  | Denmark | 0.67 | 5,550 | 6,780 | | |
  | Mexico | 0.82 | 17,720 | 18,570 | | |
  | Brazil | 0.30 | 4,330 | 6,480 | | |
  | Peru-Bolivia | 0.50 | 3,280 | 1,870 | | |
  | Chile | 1.88 | 10,670 | 2,130 | | |
- **Measured:** `cli --measure --years 1 --seeds 0-19 --play britain`, before and after. Averages over the year and all seeds:
  | | Target (ADR-064) | Before | After |
  |---|---|---|---|
  | Bankruptcies | 0 | 0 | 0 |
  | Debt of Britain, France, Prussia, years | ≤ 1.5, 3.5, 1.5 | 0.18, 0.08, 0.28 | 1.19, 0.43, 0.58 |
  | Interest of the three, share of revenue | ≤ 6%, 12%, 6% | 0.4%, 0.2%, 0.8% | 3.3%, 1.2%, 1.6% |
  | Interest of Spain and the Netherlands | – | 0%, 0.5% | 5.7%, 4.7% |
  | Crises in all 20 campaigns | – | 6 | 7 |
  - Nobody is bankrupt after three years either (seeds 0–2).
  - The targets of ADR-064 are for the small map, which has no starting debts. Its campaigns until 1914 end in the same states as before (seeds 0–3).
  - Treasuries answer with taxes. Spain takes in 16% more in 1836 than without its debt, the Netherlands 8%, and Britain 7%. So by the revenue that comes in, Spain owes 3.05 years.
  - **The first five weeks as Britain** (`first_five_weeks`, seed 42) show the same top bar as in ADR-091, but for £4k of interest on 1 February: the treasury goes from £579k to £491k instead of £494k.
- **Proof:** the `stability` tests compare each debt with the revenue that comes in, and allow 20%, for seeds 0, 1, 2, and 42. The 20 seeds fit no stage of the gate, so they were run once by hand.
- **Rejected:** *All of the debt* needs other starting budgets, another price of debt, and another aim for treasuries first, which is work for #82 if at all. Since the share is not in the save format, raising it takes no new version. *Interest by source:* the rates of Fenn are on the nominal value of bonds sold at 60 to 90.
- **Consequences:**
  - `F8` says on the first day that Britain owes 0.70 years of revenue, and 1.57 on 1 December 1836 (seed 42). The average revenue starts at twice the real one, as the treasury suggests, and Britain sells £538k of new bonds from May to October, since its first year has a deficit, with starting debts or without. Taxes then bring the debt down to 1.21 years by June 1838. So Britain is above the 1.5 of ADR-064 for some months, but not on average, which is what the target counts.
  - Treasuries still aim for one year of debt, so the differences between countries fade over decades.
  - New 1-year Earth CLI hashes, changed on purpose: state `b832f8e538bdc02401520694fc39911deb45ae1089bc38d0c3eed7a8e4be5828`, data `054f8a669def972fd05a34835936bd0427b504710ec6e57b7af95b8788e99ced`.

## ADR-093: Tighter Budget Targets, and Crises When Nobody Is Played
- **Status:** Accepted (`#82`; the operator approved the targets on 1 January 2027, and `peace_years: 18` in place of the `risk_of_war: 36` approved first, for the reason given under Rejected). Amends ADR-064, and ADR-044 item 1 for the small map. ADR-094 raises the limits for single campaigns in item 2 to 4.5 years and 17%.
- **Context:** The drift that `#82` was to mend, Prussia at 1.26 years of debt and an idle France with 28 weeks of spending in its treasury, had gone with the faster treasuries of ADR-091: none of 80 campaigns missed a target. With nobody played there was not one crisis in 20 seeds. The strongest threat stayed 12 to 24 points short, since three powers about as strong as each other get little for strength, and 24 points for peace do not outweigh 60 for the risk of war.
- **Decision:**
  1. **Averages:** with Britain, France, Prussia, or nobody idle, the average of 20 seeds meets these in 1836–65, 1866–1905, and 1906–13. Measured over 60 seeds:
     | | Target | Before (ADR-064) | Measured |
     |---|---|---|---|
     | Treasury, weeks of regular spending | 8–17 | 6–20 | 9.7–15.1 |
     | Debt, years of revenue | 0.6–1.3 | 0.3–1.5, France 3.5 | 0.73–1.12 |
     | Interest, share of revenue | ≤ 4.5% | ≤ 6%, France 12% | up to 3.6% |
     | Prices, share of base: Britain and Prussia; France | 0.75–1.0; 0.8–1.25 | 0.6–1.0; 0.6–1.35 | 0.82–0.95; 0.86–1.11 |
  2. **Single campaigns** keep the ranges of ADR-064. At most 4 of 80 may miss one instead of 2, and no longer by at most 10%. Instead, no country that acts owes more than 3.5 years of revenue or spends more than 12% of it on interest. That nobody goes bankrupt and no treasury holds more than 10% of all money stays. A rival that loses provinces in a crisis needs years to pay its debts.
  3. **Crises:** on the small map, years of peace count up to 18 instead of 8 (`peace_years` in its `ai.ron`). With nobody played, there are 2 to 6 crises a campaign on average, and at least 70% of seeds have one.
  4. **One measure:** `cli --measure` lists under `missed_together` what all seeds of a case, and under `all` what the four cases, missed of items 1 to 3, and `scripts/compare.py` prints it. Both take the numbers from the files that the `stability` tests use (`crates/sim/tests/common/`). `compare.py` runs campaigns that nobody plays by default too.
- **Measured:** `scripts/compare.py 310bbb3`, 60 seeds for each case. The 180 campaigns with an idle country end in exactly the same states as before, since somebody fights an idle country long before 18 years have passed. With nobody played: 3.7 crises (1 to 6) and 0.4 wars a campaign, in every seed, the first between December 1849 and June 1867. Eight of 240 campaigns miss a target of their own, 6 of them an idle France itself, and 6 did before.
- **Rejected:** *`risk_of_war` of 36 instead of 60* gave about as many crises. But a country with the only army has 40 points for strength, so rivals made demands in April 1836, and an idle Britain had lost two provinces by 1837. The French then had more people on the land in 1906–13 than in 1836–45 (31.2% against 30.9%), which breaks a target of ADR-091. *`peace_years` of 14 and 16:* 0.6 and 1.8 crises, below the target. *Earth:* it has crises already (ADR-088) and keeps its rules.
- **Consequences:**
  - Rivals' subsidies and charters, real starting revenue, and budget targets on Earth are `#89`, since they need save v16.
  - With crises, and nobody played, Britain and Prussia have more people in industry by 1906–13 (41% instead of 37% in Britain) and fewer on the land. Every target of ADR-091 still holds.
  - Nothing in `data/` for Earth changed, so its 1-year hashes are those of ADR-092. No change to saves.

## ADR-094: Rivals That Favor Companies, Measured Starting Budgets, Debt Targets on Earth, and Save Version 16
- **Status:** Accepted (`#89`; the operator approved the rules, numbers, targets, and the save change on 1 January 2027, and later that day the four changes to tests under item 6). Amends ADR-062, ADR-069 item 2, ADR-092, and the limits for single campaigns of ADR-093 item 2.
- **Decision:**
  1. **Subsidy of rivals:** once a month, 5 points more of what companies build, up to 25%, while the treasury holds its full reserve and the state owes at most 1 year of revenue. 5 points less below three quarters of the reserve or above 1.25 years. In between it stays.
  2. **Charters by rivals:** while the treasury is below its reserve, it sells one to the only company in an industry, the one that pays the most first, and the next one a year later at the earliest. The numbers of both rules are in `ai.ron` under `companies`.
  3. **Starting averages:** `CountryDef::weekly` in the scenario holds what each country on Earth takes in and regularly spends in a week, in place of a guess from its treasury. `scripts/earth/budgets_1836.csv` has the means of seeds 0 to 2 over the first year; `scripts/earth/budgets.py` measures them again. The small map has none and keeps the guess.
  4. **The first week does not count** toward the averages. It ends with the first settlement, so its ledger is empty.
  5. **Targets on Earth,** averages of 1836 to 1838 over 20 seeds with nobody played: see the table. The 20 campaigns fit no stage of the gate and were run once by hand. In `stability`, seed 42 has to meet the same numbers (`earth_three_years.rs`), since seeds differ by less than a tenth of a year of revenue.
  6. **Changed tests,** each asked for with what had been measured: the treasury of the United States may hold 40 weeks of spending on average instead of 30. A country that acts may owe 4.5 years of revenue in a campaign and spend 17% on interest instead of 3.5 and 12%. What a tax on profits does to buildings is added up over 60 seeds instead of 20. One test each in `crates/app` and `crates/cli` starts from another campaign. Not asked for: what trade pacts bring is added up over 20 seeds instead of judged in each of 6.
  7. **Save version 16** adds `CountryDef::weekly` and `AiDef::companies`. Older campaigns load without the first, which only the first day reads, and with the numbers of items 1 and 2, so their rivals follow the new rules from then on. The state has the same shape. `save_v16.bin` joins the fixtures that must never be regenerated.
- **Measured on Earth:** `cli --measure --years 3 --seeds 0-19 --play nobody`, lowest and highest seed in brackets. No bankruptcies in any country.
  | | Debt before | Debt, years of revenue | Target | Interest, share of revenue (≤ 12%) |
  |---|---|---|---|---|
  | Britain | 1.28 | 1.42 (1.41–1.43) | ≤ 1.7 | 4.5% |
  | France | 0.52 | 0.44 (0.42–0.46) | ≤ 1.0 | 1.3% |
  | Prussia | 0.67 | 0.68 (0.66–0.69) | ≤ 1.0 | 2.1% |
  | Spain | 2.06 | 2.42 (2.39–2.44) | ≤ 3.0 | 8.5% |
  | Netherlands | 2.32 | 2.74 (2.67–2.80) | ≤ 3.0 | 9.6% |
- **Measured on the small map:** `scripts/compare.py 5b67708`, 60 seeds for each case.
  - 21 of 532 figures moved, debts by 0.02 years of revenue at most. Few enough campaigns miss a target of their own, as before.
  - Subsidies cost 0.09% of revenue and fees bring 0.24%, as in the scratch copy of the issue. Each rival sells a charter every 7 to 10 years.
  - **Prussia owes 4.2 years in 2 of 60 campaigns** that nobody plays (seeds 0 and 58), after giving in to France twice without a war, with about a third fewer people than usual. That is chance and not the new rules: over seeds 60 to 359 it is none of 300 with them, none before `#89`, and 2 with both switched off.
  - **An idle France misses its average for the treasury** in 1906–13 over 60 seeds: 18.5 weeks instead of at most 17. Two campaigns with 100 and 152 weeks make up the difference. Over 200 other seeds it is 17.2 (standard error 1.1), and was 16.7 before. The 20 seeds of the gate have 16.5.
- **Why the United States hold so much:** they still start with £140,000, but really spend £2,840 a week and not £10,800, as the guess from the treasury had it. That is 49 weeks. They owe nothing, as in 1836, and spend the rest slowly.
- **Rejected:** *One factor for all guesses:* they are 1.3 (Prussia) to 5.4 (United States) times the real revenue. *A smaller treasury for the United States* would change the opening. *Charters without the yearly limit:* China sold six in three years.
- **Consequences:**
  - `F8` says on the first day that Britain owes 1.36 years of revenue instead of 0.70, and there is no jump later.
  - On Earth hardly any company builds in the first three years, so subsidies cost almost nothing there.
  - New 1-year Earth CLI hashes, changed on purpose: state `6136c9a509b0ba075a0097290b719fd0d0a3da64ea501c1a29f242404dac9ae8`, data `9d9d724bfc7fe4ef8304c0be2a8cc8fb03450f5691783fb126a5f4457d3111fc`.

## ADR-095: Start Screen, and Saves in a Folder of the Player
- **Status:** Accepted (`#76`; the operator approved the mockups of 1 January 2027, and with them items 1 to 4)
- **Context:** A campaign could be chosen only with `--play`, and saves existed only as bytes in tests.
- **Decision:**
  1. **Start screen** unless `--play`, `--seed`, or `--stress` says what to start: the newest campaign that can be loaded, recent saves, and a new campaign with map, country, and seed. The seed is random each time and can be typed. `--play` without `--seed` keeps 42. `--seed` is new in `app`; only `cli` had it.
  2. **Folder:** `~/Library/Application Support/Iron Ledger/Saves`, one file of `.ironledger` for each campaign saved. On Linux, where only developers run it, `~/.local/share/Iron Ledger/Saves`.
  3. **Autosave** every 5 minutes of real time if something has changed, and before loading, leaving, or quitting. The last three are kept for each country and map, the oldest is replaced. If it fails before loading or leaving, the player stays in the campaign and may go on without saving. `⌘Q` cannot be held up, so there the reason goes to the terminal.
  4. **Files that cannot be loaded** stay listed with the reason (damaged, from a newer version, no save) and are never changed or deleted. The game asks before it replaces a save.
  5. **No half files:** bytes go to a file of another name, are forced to the disk, and then take the place of the old save in one step.
  6. **Each campaign gets a new `Runner`,** built away from the window, which then swaps the two. The running thread never changes its world, so a file that fails to load cannot touch the running campaign, and definitions and snapshot always belong together.
  7. **The runner gives the bytes** between two days, in order with the commands sent before (`Runner::save`). `app` reads and writes the files on a thread of their own.
- **Not in a save:** charts, the Watch list, and the place of the map start anew after loading, and the seed is not shown. All of it would need a new format, and version 16 stays as it is.
- **New dependency:** `chrono` with the feature `clock` only, for the local time of day when a file was saved. The standard library has no time zones.
- **Also fixed:** `⌘K`, `⌘[`, and `⌘]` compared the keys held with `==`. On a Mac `⌘` sets two fields, so they could not match there.
- **Consequences:** A save of Earth has 32 MB on the first day and 42 MB after eight months, where it stays; writing and loading take less than 0.3 s in the container. Figures on the start screen and about files belong to no running campaign, so they are plain text without a derivation. No change to rules, `data/`, saves, or hashes.

## ADR-096: Every Figure of a Day, Packed
- **Status:** Accepted (`#78`; the operator chose it from three contracts on 1 January 2027); amends ADR-054 items 2 to 4, and ADR-082 item 4
- **Context:** A snapshot of Earth took 315 ms in the container and another 60 to 85 ms to free, in whichever thread let go of it last. Only 70 to 120 ms of that went into working out its 1.31 million figures. The rest went into a `BTreeMap` in which each figure had a list of terms of its own, the index of ADR-054 (63 ms), and the list of measures (46 ms). The history then worked out every figure of the last day of a week once more, in 306 ms.
- **Decision:**
  1. `Snapshot::figures` is an `Arc<Figures>`: sorted measures in one list a kind, all values in one array, and all terms in a few. It can only be read, through `value`, `get` (with the terms), `values_from` (along one kind), `iter`, and `measures`. Nobody outside of `crates/defs` sees how it is kept.
  2. Threads fill one `Batch` for each 5,000 measures. Derivations write their terms one behind the other.
  3. Values are always worked out with their terms. To leave those out saved only 12 ms, and now the history takes its values from the figures that the snapshot of the same day shares.
  4. Every good has a market at every place, so `Figures` finds a market by its place in that grid and looks whether it is the right one. All other measures are searched for in the list of their kind.
  5. A table sorts each share of its rows in the thread that reads it, and then joins the shares.
- **Alternatives, for the operator:**
  - *A frozen copy of the world, from which the window works out what a screen asks for:* about 100 ms a snapshot, but `sim::Overview` would have to own its world, and each kind of measure would need its own check for what is gone. **To be taken up when a full-size week at speed 3 misses its 0.7 s on the operator's Mac.** Screens would hardly change, since they know only the calls of item 1.
  - *Only the figures that the open screens have asked for:* cheaper still, but a screen just opened would wait for the simulation, up to a whole market day, against `D4`.
  - *Tried and dropped:* sorting the measures kind by kind in several threads took as long as one plain sort.
- **Measured before and after** (container with 4 cores, release build, Earth on day 34, median of 9):

  | | before | after |
  |---|---|---|
  | build a snapshot | 315 ms | 209 ms |
  | free it | 59 to 85 ms | 1.6 ms |
  | a week of history | 306 ms | 204 ms, and the snapshot of that day then takes 4 ms |
  | seven snapshots and the history, added up | 2.5 s | 1.5 s |
  | memory of one more snapshot | 282 MB | 181 MB |
  | `F3`, World, not grouped, by price: first frame of a day | 23 ms | 9 ms |

- **Consequences:**
  - All 1.31 million figures of Earth on five days, all those of a war on the small map on six days up to its tenth year, and the weeks of their histories are the same as before, bit by bit, terms included. Rules, `data/`, saves, and both hashes did not change.
  - The flat list of World by price takes a little more than the 8.3 ms of a frame in the container. By stock it takes 7 ms.
  - On the operator's Mac, 60 days of Earth at speed 3 took about 5 s, timed by hand. With that list open at speed 3, p95 was 4.10 ms on the CPU and 4.57 ms on the GPU, in January 1837. The frozen world is therefore not needed now.
  - Tests that need other numbers pack them anew with the helpers in `crates/app/src/ui/tests/figures.rs`.
