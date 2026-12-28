# STATE
Snapshot, not a log. Overwrite fields; history is in git.

focus: M0 (#1) complete: pinned egui 0.33 workspace, simulation runner thread, single-window shell, F12 overlay
phase: Phase 1 — Vertical Slice (M0 complete, confirmed on macOS)
active_locks: none
next_issue: "#2 — [M1a] Core defs Contracts & cli Hash Harness"
next_step: Merge the M0 pull request, then start #2 on branch claude/m1a-defs-cli (Recommended: Claude Code, high-reasoning tier)
awaiting_operator: Confirm Mac-local `git config core.hooksPath .githooks` and Claude Code trust prompt if not yet done

## Last Completed
- M0 (#1): confirmed by the operator on a MacBook Pro (release build, 2026-12-28). At speed 5, F12 reads p95 CPU 0.42 ms and GPU 1.99 ms against the 8.3 ms target; keys, docked pane, Inspector, dark theme, and closing mid-run all work as expected.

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
