# Iron Ledger

An 1836–1914 Earth grand strategy, economic, and naval/military simulation for macOS built around *Victoria 3* economic/political depth and *Aurora 4X* UI-first granular physical bookkeeping. Every trade route, colonial supply chain, and fleet/army ration runs on one physical nodal freight graph, and every derived number opens a clickable breakdown in the Inspector.

The shipped default scenario (`data/`) is the full **1836–1914 Earth** map (56 countries, 2,500 nodes, 6,134 links, 50 goods). The smaller Phase 1 vertical slice (**North Atlantic & Channel 1836**: Britain, France, Prussia, and 2 frontiers across 12 nodes, 24 links, and 10 goods) lives in `data/north_atlantic/` and is used for 78-year balance runs.

## Workspace Layout

Dependencies point strictly inward (`app -> runner -> sim -> defs`, `cli -> sim -> defs`):

| Path | Responsibility |
|---|---|
| `crates/defs` | Shared contracts, typed IDs, `.ron` edge validation, and built-in fallback rule tables |
| `crates/sim` | Pure, deterministic headless simulation (no UI, I/O, clock, threads, or `HashMap`/`HashSet`) |
| `crates/runner` | Dedicated simulation thread (`crossbeam-channel` commands in, `arc-swap` `Arc<Snapshot>` out) |
| `crates/app` | Native single-window `eframe`/`egui` (wgpu/Metal) console shell, map lenses, ledgers, Inspector |
| `crates/cli` | Headless batch runner for deterministic `blake3` state hashing, recording, replay, and multi-seed measurement |
| `data/` | Earth `.ron` definitions (`data/north_atlantic/` holds the 12-node slice; 8 optional rule files override built-in fallbacks: `economy`, `governance`, `military`, `diplomacy`, `ai`, `livelihoods`, `budget`, `companies`) |
| `scripts/` | Verification gate (`verify.py`, `gate.json`), landing helper (`land.py`), balance comparison (`compare.py`), coastline builder (`build_coastlines.py`), and Earth generator (`generate_earth.py`, `scripts/earth/`) |

## Build & Run

Requires Rust stable. On macOS, release builds target Apple Silicon Metal via `egui-wgpu`.

```sh
# Run the native desktop console; the start screen asks for map, country, and seed
cargo run --release -p app

# Skip the start screen (without --seed: 42)
cargo run --release -p app -- --play france --seed 7

# Run the 500+ row virtualized table stress mode with F12 frame-time overlay
cargo run --release -p app -- --stress

# Run a 1-year headless Earth simulation and print deterministic blake3 hashes
cargo run --release -p cli -- --years 1 --seed 42

# Measure 20 seeds on the North Atlantic slice against balance targets
cargo run --profile qa -p cli -- --measure --years 78 --seeds 0-19 --data data/north_atlantic
```

### CLI Flags (`cli`)

```text
usage: cli --years <N> --seed <S> [--data <dir>] [--play <country|nobody>] [--record <command_log>]
       cli --replay <command_log> [--data <dir>] [--play <country|nobody>]
       cli --measure --years <N> --seeds <A|A-B> [--data <dir>] [--play <country>]...
           [--set <file.group.value=number|bool>]... [--slow-ms <N>] [--jobs <N>]
           [--save-on <yyyy-mm-dd> --save-dir <dir>]
```

| Flag | Description |
|---|---|
| `--data <dir>` | Directory containing `.ron` definition files (default: `data`) |
| `--years <N>` | Years to simulate from scenario start (`1 Jan 1836`) |
| `--seed <S>` | Deterministic RNG seed (`ChaCha8Rng`) |
| `--play <country\|nobody>` | Override scenario player (or `nobody` so AI runs every country) |
| `--record <file>` | Write accepted `WorldCommand` log for exact replay |
| `--replay <file>` | Replay a recorded command log and verify the final `blake3` state hash |
| `--measure` | Run multi-seed campaigns and output JSON metrics against balance targets |
| `--seeds <A\|A-B>` | Single seed or inclusive range for `--measure` |
| `--set <k=v>` | Override a numeric/bool field in `ai`, `budget`, or `diplomacy` during `--measure` |
| `--slow-ms <N>` / `--jobs <N>` | Slow-day threshold (ms) and worker thread count for `--measure` |
| `--save-on <date> --save-dir <dir>` | Write campaign saves on a given date during `--measure` |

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
| `F10` | Diplomacy & Colonization (powers, pacts, plays, wars, fronts, colonies, Concert) |
| `F11` | Research & Event Log (3-branch tech tree, share presets, filterable log) |
| `F12` | Toggle CPU/GPU p95 frame-work-time overlay (`<= 8.3 ms` target) |
| `⌘K` | Open / close searchable Command Palette (works from focused text fields) |
| `⌘S` / `⌘O` | Open Save / Load dialog |
| `⌘[` / `⌘]` | Navigate Inspector selection history back / forward |
| `Esc` | Close the right-hand Inspector drawer (closes open popup menus first) |

### Map Lenses

Switch via the top-bar selector or `⌘K`: **Political / Ownership**, **Price of Good**, **Shortage**, **Freight Load**, **Standard of Living**, and **Military Supply / Fronts**.

Clicking any numeric cell opens its pure `explain_*` derivation in the Inspector with clickable causal links and a 10-year sparkline.

## Verification Gate

```sh
# Fast tier while iterating (fmt, clippy -D warnings, workspace tests, file/boundary/doc checks)
python3 scripts/verify.py --fast --if-changed

# Full tier before landing or pushing to main (adds qa stability, full-size runner/cli, and app-ignored/capture_screens)
python3 scripts/verify.py --if-changed

# Perf tier for hot paths, rendering, or build-profile changes (criterion bench, perf-cli, perf-runner, perf-app)
python3 scripts/verify.py --perf --if-changed
```

The `qa` Cargo profile enables release speed with `debug-assertions` and `overflow-checks`. Gate configuration lives in [scripts/gate.json](scripts/gate.json).

## Governance & Architecture Docs

- [AGENTS.md](AGENTS.md) — Engineering rules, crate locks, loop breaker, and handoff protocol
- [ARCHITECTURE.md](ARCHITECTURE.md) — Module boundaries, state flow, and invariants
- [docs/DESIGN_INTENT.md](docs/DESIGN_INTENT.md) — Locked product pillars (`D1`–`D7`)
- [docs/DESIGN_BRIEF.md](docs/DESIGN_BRIEF.md) — Full vertical-slice product and math specification
- [docs/DECISIONS.md](docs/DECISIONS.md) — Architectural Decision Records (`ADR-001`–`ADR-096`)
- [docs/ROADMAP.md](docs/ROADMAP.md) — Phase roadmap and exit criteria
- [docs/STATE.md](docs/STATE.md) — Current snapshot, open problems, and macOS verification checks
