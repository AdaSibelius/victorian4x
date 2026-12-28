# STATE
Snapshot, not a log. Overwrite fields; history is in git.

focus: M0 (#1) built: pinned egui 0.33 workspace, simulation runner thread, single-window shell, F12 overlay
phase: Phase 1 — Vertical Slice (M0 seen running on macOS; speed-5 checks pending)
active_locks: none
next_issue: "#2 — [M1a] Core defs Contracts & cli Hash Harness"
next_step: Merge the M0 pull request, then start #2 on branch claude/m1a-defs-cli (Recommended: Claude Code, high-reasoning tier)
awaiting_operator: macOS GUI checks for M0 (below); confirm Mac-local `git config core.hooksPath .githooks` and Claude Code trust prompt if not yet done

## macOS checks for M0 (#1)
Seen on the operator's MacBook Pro (release build, 2026-12-28, screenshot): the window, top bar, map area and Event Log draw correctly, and F12 reads p95 CPU 0.37 ms and GPU 4.73 ms while **paused**. Still to confirm: steps 2 to 5. F-keys need `fn` unless macOS is set to use them as standard function keys; macOS also claims F11 (Show Desktop) by default.

1. (Done) Run `cargo run --release -p app`. Expect one window: top bar with "1 Jan 1836", dark map area, Event Log strip.
2. Press `Space`, `1` to `5`, `⇧Space`. Expect the date to move, faster at each speed; `⇧Space` stops on the next 1 January and adds an Event Log row.
3. Press `F3`, then `F2`; open Inspector from the top bar, then press `Esc`. Expect Markets to dock beside the map and close again, and the Inspector to close.
4. Press `F12`, then `5`, and wait 10 seconds. Expect CPU and GPU p95 both "within 8.3 ms". Send back a screenshot.
5. Close the window at speed 5. Expect the terminal prompt to return at once with no error.

## Open problems
| problem | impact | evidence |
|---|---|---|
| A simulation-thread crash does not wake the UI, so "Simulation stopped" appears only after the next command | The date looks frozen until a key is pressed; harmless while a tick only counts days, fix before `sim` gains real logic | `crates/app/src/app.rs` learns of it only from a failed `send` |

## Deferred
| item | reason |
|---|---|
| Cargo warns about unused workspace dependencies (`blake3`, `ron`, `postcard`, `rand`, `rand_chacha`, `serde`, `criterion`) | Pinned for #2 and later; each warning ends when a crate uses it |
| `SLICE-ONLY` Floyd-Warshall replacement | Scheduled for Phase 2 Epic `#16` after vertical slice (`#14`, `#15`) |
| Full 2,500-node Earth map, 50 goods, full tech tree, Concert of Europe | Scheduled for Phase 2 Epics `#17`–`#19` |
