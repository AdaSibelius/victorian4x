# Iron Ledger

An 1836–1914 Earth grand strategy, economic, and naval/military simulation for macOS built around *Victoria 3* economic/political depth and *Aurora 4X* UI-first granular physical bookkeeping. Every trade route, colonial supply chain, and fleet/army ration runs on one physical nodal freight graph, and every derived number opens a clickable breakdown in the Inspector.

Phase 1 (the current vertical slice) covers the **North Atlantic & Channel 1836** theater: **Britain** (default player), **France**, **Prussia**, and 2 colonizable frontiers (**West African Coast**, **Cape Outpost**) across 12 nodes, 24 links, and 10 trade goods.

## Workspace Layout

Dependencies point strictly inward (`app -> runner -> sim -> defs`, `cli -> sim -> defs`):

| Path | Responsibility |
|---|---|
| `crates/defs` | Shared contracts, typed IDs, `.ron` edge validation, and built-in fallback rule tables |
| `crates/sim` | Pure, deterministic headless simulation (no UI, I/O, clock, threads, or `HashMap`/`HashSet`) |
| `crates/runner` | Dedicated simulation thread (`crossbeam-channel` commands in, `arc-swap` `Arc<Snapshot>` out) |
| `crates/app` | Native single-window `eframe`/`egui` (wgpu/Metal) console shell, map lenses, ledgers, Inspector |
| `crates/cli` | Headless batch runner for deterministic `blake3` state hashing, recording, and command replay |
| `data/` | Scenario and balance definitions in `.ron` (`economy.ron` and `ai.ron` override built-ins) |
| `scripts/` | Verification gate (`verify.py`, `gate.json`) and landing helper (`land.py`) |

## Build & Run

Requires Rust stable. On macOS, release builds target Apple Silicon Metal via `egui-wgpu`.

```sh
# Run the native desktop console; the start screen asks for map, country, and seed
cargo run --release -p app

# Skip the start screen (without --seed: 42)
cargo run --release -p app -- --play france --seed 7

# Run the 500+ row virtualized table stress mode with F12 frame-time overlay
cargo run --release -p app -- --stress

# Run a 10-year headless simulation and print deterministic blake3 hashes
cargo run --release -p cli -- --years 10 --seed 42
```

### CLI Flags (`cli`)

```text
usage: cli --years <N> --seed <S> [--data <dir>] [--record <command_log>]
       cli --replay <command_log> [--data <dir>]
```

| Flag | Description |
|---|---|
| `--data <dir>` | Directory containing `.ron` definition files (default: `data`) |
| `--years <N>` | Years to simulate from scenario start (`1 Jan 1836`) |
| `--seed <S>` | Deterministic RNG seed (`ChaCha8Rng`) |
| `--record <file>` | Write accepted `WorldCommand` log for exact replay |
| `--replay <file>` | Replay a recorded command log and verify the final `blake3` state hash |

## Controls & Keyboard Shortcuts

The shell is single-window and dark-themed (regardless of macOS appearance). On macOS, unobtrusive audio cues (`D7`) play for interrupts, alerts, and refusals and can be muted from the top bar.

### Time & Pacing

| Key | Action |
|---|---|
| `Space` | Pause / resume last numbered speed |
| `1` – `5` | Simulation speeds (`1`, `3`, `10`, `30`, `240` days/sec) |
| `⇧Space` | Run to next interrupt |

Urgent diplomatic events (demands made of the player, war declarations, peace offers, and captured nodes) pause at every speed.

### Screens & Panels

| Key | Screen / Action |
|---|---|
| `F1` | Cabinet Overview (summary, alerts by kind of problem, construction queue) |
| `F2` | Companies (places of business, cash, profit, tax, market share, charters) |
| `M` | Map Focus (closes docked pane to full-screen schematic map) |
| `F3` | Markets (prices, supply/demand, flows by node and good) |
| `F4` | Production & Construction (buildings, method switching, queues) |
| `F5` | Logistics (rail, canal, road, and sea links, load, upgrades, priority, carriers) |
| `F6` | Population (professions, wages, unemployment, standard of living) |
| `F7` | Politics & Laws (interest groups, clout, approval, unrest, laws) |
| `F8` | Treasury (weekly/52-week ledger, debt/credit limit, income tax, tariffs) |
| `F9` | Designs & Forces (component ship/army designer, yards, fleets, armies) |
| `F10` | Diplomacy & Colonization (powers, pacts, plays, wars, fronts, colonies) |
| `F11` | Research & Event Log (3-branch tech tree, share presets, filterable log) |
| `F12` | Toggle CPU/GPU p95 frame-work-time overlay (`<= 8.3 ms` target) |
| `⌘K` | Open / close searchable Command Palette (works from focused text fields) |
| `⌘[` / `⌘]` | Navigate Inspector selection history back / forward |
| `Esc` | Close the right-hand Inspector drawer (closes open popup menus first) |

### Map Lenses

Switch via the top-bar selector or `⌘K`: **Political / Ownership**, **Price of Good**, **Shortage**, **Freight Load**, **Standard of Living**, and **Military Supply / Fronts**.

Clicking any numeric cell opens its pure `explain_*` derivation in the Inspector with clickable causal links and a 10-year sparkline.

## Verification Gate

```sh
# Fast tier while iterating (fmt, clippy -D warnings, workspace tests, file/boundary/doc checks)
python3 scripts/verify.py --fast

# Full tier before landing or pushing to main (adds release/qa build, 50y/20-seed stability, 10y CLI gate, criterion bench check)
python3 scripts/verify.py
```

The `qa` Cargo profile enables release speed with `debug-assertions` and `overflow-checks`. Gate configuration lives in [scripts/gate.json](scripts/gate.json).

## Governance & Architecture Docs

- [AGENTS.md](AGENTS.md) — Engineering rules, crate locks, loop breaker, and handoff protocol
- [ARCHITECTURE.md](ARCHITECTURE.md) — Module boundaries, state flow, and invariants
- [docs/DESIGN_INTENT.md](docs/DESIGN_INTENT.md) — Locked product pillars (`D1`–`D7`)
- [docs/DESIGN_BRIEF.md](docs/DESIGN_BRIEF.md) — Full vertical-slice product and math specification
- [docs/DECISIONS.md](docs/DECISIONS.md) — Architectural Decision Records (`ADR-001`–`ADR-052`)
- [docs/ROADMAP.md](docs/ROADMAP.md) — Phase roadmap and exit criteria
- [docs/STATE.md](docs/STATE.md) — Current snapshot, open problems, and macOS verification checks
