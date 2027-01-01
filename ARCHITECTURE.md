# ARCHITECTURE.md: boundaries, flow, invariants

Doc contract (checked by the gate):
- Record what stays true when files are added: boundaries, flows, reasons.
- Leave out file lists, line counts, export lists, version history, and status; they go stale and `git ls-files` or search answers them live.
- Name directories and at most one entry point per boundary.
- Edit in place. Delete a row when it stops being true.

## 1. Boundaries
| boundary | directory | owns | may import | must not know about | entry point |
|---|---|---|---|---|---|
| contracts | `crates/defs/` | static schemas, typed IDs, commands, snapshot contracts | nothing | everything else | `crates/defs/src/lib.rs` |
| core | `crates/sim/` | deterministic simulation rules, state transitions, pure `explain_*` derivations | `defs` | UI, threads, network, clock, storage, unseeded RNG | `crates/sim/src/lib.rs` |
| runner | `crates/runner/` | dedicated simulation thread and its short-lived helpers, command channel, snapshot projection, history, atomic snapshot swap, bytes of a save between two days | `sim`, `defs` | UI widgets, rendering, direct shell state | `crates/runner/src/lib.rs` |
| shell | `crates/app/` | native `egui`/`eframe` Metal UI, persistent schematic map, docked ledgers, inspector, audio cues, save I/O | `runner`, `sim`, `defs` | direct mutation of `sim` state | `crates/app/src/main.rs` |
| cli | `crates/cli/` | headless batch simulation, deterministic `blake3` hashing, replay, measuring many campaigns | `sim`, `defs` | UI, rendering, `runner` | `crates/cli/src/main.rs` |
| content | `data/` | declarative `.ron` scenario, goods, buildings, methods, techs, and component definitions | nothing | code | validated by `crates/defs` |

Enforced by `boundaries` in `scripts/gate.json`. A new boundary needs a row here and an entry there in the same commit.

## 2. State and data flow
```text
input -> app -> Command (crossbeam-channel) -> runner -> sim (daily/weekly/monthly/yearly tick) -> Arc<Snapshot> (arc-swap) -> app -> render
```
| question | answer |
|---|---|
| source of truth | `sim::World` owned exclusively by the simulation thread (`crates/runner`) or headless driver (`crates/cli`) |
| only way to change it | `WorldCommand` values, checked by `World::submit` and applied at the start of the next tick; the UI sends them as `Command::World`. Pacing `Command`s (speed, pause, step) stop at `crates/runner`, so they cannot reach the replay log |
| what rivals do | `crates/sim/src/ai.rs` gives the same `WorldCommand`s through the same checks, inside the tick, for every country but the one that `Scenario::player` names; they follow from the state, so the replay log leaves them out. So do the projects of private owners and companies and the founding of companies, which happen in every country without a command |
| derived state | recomputed, not stored; exceptions: immutable `Arc<Snapshot>` published via `arc-swap` per UI frame and weekly `Arc<History>`, which is not saved, and the calendar of arrivals that `Shipments` keeps in step with its list and rebuilds on load |
| how another campaign begins | starting and loading build a new `Runner` with its own `World` away from the UI thread, and the window swaps the two; no running world is ever replaced from outside (ADR-095) |
| how a snapshot gets its figures | `crates/runner` takes one `sim::Overview` of the world, an index of who and what is where, lists every `Measure`, and shares them out among the cores, which fill packed `defs::Figures`; the index is dropped with the last figure and never kept until the next day (ADR-054). On the last day of a week, history and snapshot share one set of figures (ADR-096) |
| persistence | versioned, checksummed `postcard` saves and command logs, encoded in `crates/sim` as bytes and written to disk by the driver. In `crates/app` a thread of its own does so, each file whole or not at all; a save contains its definitions, a command log only their hash; loader migrates every shipped version |
| randomness and time | passed in from outside core; single seeded `ChaCha8Rng` and fixed daily tick date stored with state |

## 3. Invariants
An invariant without a reason gets broken by the next agent; one without enforcement gets broken quietly.

| id | invariant | why | enforced by |
|---|---|---|---|
| I1 | core runs without shell | fast headless tests and simulation | gate boundary `core-is-pure` |
| I2 | state changes only through the mutation path | one place to validate, log, and replay | Cargo crate isolation (`app` talks to `sim` via `runner` commands) and command-log replay test |
| I3 | same seed and inputs give the same result | bugs reproduce, balance runs compare | deterministic `blake3` hash and replay test in `crates/cli`; fifty years for each of twenty seeds in the `stability` stage of the full gate |
| I4 | old saves load | user progress is not recoverable by us | save fixture per shipped version in `crates/sim/tests/fixtures/` |
| I5 | every number about the running campaign has a derivation that adds up to it; numbers on the start screen and about files of saves are plain text | `D4`: nothing is opaque | tables accept only a `Measure`; projection test in `crates/runner` and click test in `crates/app` |
| I6 | all money, that of companies included, less the notes of the banks stays the same | a leak would look like growth or a slump, and balance runs would measure it | conservation test in `crates/sim/tests/economy`, and every week of the `stability` runs |

## 4. Adding a feature
1. Find the owning boundary in section 1. If two fit, the rule goes in core and its display in shell.
2. Contract: add or extend the schema or type first. Saved-data change (any type inside `sim::State` or `defs::Defs`): bump version, add migration and fixture.
3. Core: implement as a function from state and input to new state and events.
4. Test at the core entry point with a fixed seed, asserting behavior.
5. Shell: display it, including empty, error, and extreme states.
6. Run the fast gate, then observe it running (AGENTS.md section 9 when only the operator can launch it).
7. Boundary, flow, or invariant changed? Edit this file. Otherwise leave it alone.

## 5. Decisions that look wrong but are deliberate
| decision | reason | revisit when |
|---|---|---|
| The first companies are the carriers, one for each country and with the same number, whether or not they run anything (ADR-068) | Links find their carrier from who governs their ends, so nothing has to follow a border that moves | A country may have several carriers |
| Single-window docked split-pane UI (no multi-viewport OS windows) | Avoids macOS Metal multi-viewport glitches while keeping persistent map spatial context | `egui`/`eframe` macOS multi-viewport stabilizes and operator asks for floating OS windows |
| Freight routes are searched anew every week and never cached (ADR-053) | A cache would need word of every blockade, upgrade, war, pact, and occupation, and one missed notice would send goods along a closed way. One search per good from all its sellers at once is cheap enough | Weekly trade has to keep up with speeds 4 and 5 on the full map |
| A market hears only of its cheapest supplier at home, at frontiers, and abroad, not of every seller | Matching every seller with every market grows with the square of the map | Players miss trades that would have paid |
| Saves embed all definitions | State refers to definitions by position, so edited `data/` would silently change what an old save means | Players need balance fixes in running campaigns |
| `sim::Overview` has some of the same `explain_*` as `World` | Whoever asks for one figure should not pay for an index, and whoever asks for all cannot afford a search for each. Both hand what they found to the same derivation, and a test compares them bit by bit | Snapshots hold only the figures on screen |
| No `HashMap` or `HashSet` in `crates/sim` | Hash iteration order varies across runs and platforms, breaking deterministic `blake3` replay | Never — determinism is a permanent invariant |
