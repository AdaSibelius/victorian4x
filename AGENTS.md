# AGENTS.md: engineering rules for every agent and tool

project: Iron Ledger | purpose: 1836–1914 Earth grand strategy, economic, and naval/military simulation for macOS with inspectable physical bookkeeping | stack: Rust stable Cargo workspace (defs, sim, runner, app, cli) + egui/eframe on macOS Metal + RON data
run: `cargo run -p app` | fast gate: `python3 scripts/verify.py --fast` | full gate: `python3 scripts/verify.py` | perf gate: `python3 scripts/verify.py --perf` | gate config: `scripts/gate.json`

The gate enforces file size, import boundaries, banned patterns, doc budgets, types, and tests. Those rules live in `gate.json`, not here; read its failure output for the reason and fix. Three tiers: `fast` (while working), `full` (`fast` + `full` stages, at landing and before pushing to main), and `perf` (`perf`-tier stages only, for hot paths, rendering, or build profiles). Under `--if-changed` or `--tree`, each stage is skipped when its per-stage `inputs` git tree hash (excluding `**/*.md`) matches a local pass stamp or `origin/main` (fallback `main`) when it is an ancestor of `HEAD`; static checks always run.

## 1. On-demand docs
Do not load these at session start; each costs context on every turn.

| file | holds | read when | update when |
|---|---|---|---|
| `docs/STATE.md` | current focus, open problems, next step | resuming work, "what's next", planning | last commit before landing; overwrite, do not append (git log is the history) |
| `docs/ROADMAP.md` | ordered phases with exit criteria | choosing or scoping a phase | phase finished or operator changes priorities |
| `docs/DESIGN_INTENT.md` | locked creative and product decisions | work changes anything the user sees, reads, hears, or plays | only after operator approval |
| `docs/DECISIONS.md` | locked ADRs and spec judgment calls | before architecture or spec decisions; read its first 20 lines, then only the ADRs that its search commands find | whenever a spec/architecture judgment call is made |
| `docs/DESIGN_BRIEF.md` | full product, math, and vertical-slice spec (v3) | scoping milestones or checking formulas | only after operator approval |
| `ARCHITECTURE.md` | boundaries, state flow, invariants, feature recipe | adding a module, crossing a boundary, touching saved data | a boundary, invariant, or flow changes |

If a doc and the code disagree, trust the code and fix the doc in the same commit.

## 2. Before editing
1. `git status` and `git branch --show-current`. Uncommitted changes you did not make belong to another agent: leave them and work in your own worktree (section 7).
2. Search for an existing function, type, constant, or data entry before creating one. Extend it when the meaning matches; duplicated logic drifts and the operator cannot see it.
3. Before starting an issue, compare each acceptance criterion with the ADRs and estimate how long its proof runs. If one contradicts an ADR, or its proof fits no gate stage, ask the operator right away (section 6).
4. For work spanning more than one module, state in at most 5 lines: modules touched, what is reused, saved-data impact, how it will be proven. Then proceed without waiting, unless section 6 applies. An issue with more than about three systems is split into issues that land one by one, before any code is written. A system is a set of rules that could land alone; a new screen, a save version, or performance work counts as one too.

## 3. Modularity
- One responsibility per file, one owner per piece of state. If describing a file needs "and", split it.
- Dependencies point inward: presentation -> core -> data contracts. Core stays free of UI, network, clock, and unseeded randomness so it can be tested headless and replayed.
- Validate external data (files, network, user input, model output) once at the edge; trust types inside.
- When the gate reports a file over its limit, extract a cohesive responsibility. Do not split by line count or compress formatting; that hides the problem.
- Change the smallest surface that solves the task. Leave unrelated cleanup as a one-line note in STATE.
- Not in the codebase: speculative options, unused code, wrappers with one caller, comments restating code, stubs presented as finished, catch blocks that hide errors, silent fallbacks to fake data.
- New dependency: only if it replaces substantial code, is maintained, and its license fits. Name it in the report.

## 4. Tests
- A test proves behavior the operator would notice breaking. Check it: break the code under test and the test should fail.
- Expected values come from the spec, hand calculation, or an invariant. Values copied from current output only prove the code does what it does.
- Bug fix: reproduce with a failing test first, then fix.
- A red test means the code or the spec is wrong. Change an expectation only when the intended behavior changed, and say so in the commit message.
- Mock only process edges (network, clock, filesystem). Mocking the unit under test proves nothing.
- Prefer invariants and seeded simulations over snapshots for generated or emergent systems.
- Tests are deterministic: fixed seeds, no sleeps, no live network.
- No campaigns of 78 years on the full Earth map: three take two hours, and the operator finds that not worth it. Use the small map in `data/north_atlantic/` for long runs, and one to three years on Earth for what only Earth shows; bolder rivals (`risk_of_war` in `ai.ron`) bring crises within that time, and a war on a player who never answers (`crates/cli/tests/earth_war.rs`).

## 5. Loop breaker
Same failure means same gate stage and same root error, even if the line moved.

| occurrence | action |
|---|---|
| 1st | read the full error and failing path, state one hypothesis, fix |
| 2nd | discard the first hypothesis, add evidence (log, minimal repro, bisect), try a different cause |
| 3rd | stop editing, revert to the last passing commit, report |

Report format: `Escalation: <problem> | tried: <1>, <2> | evidence: <what is known> | options: <A>, <B> | recommend: <one>`
Past two attempts, extra patches usually add damage. Never clear a failure by loosening the gate, skipping a test, or suppressing a type error.

## 6. Operator approval gate
Ask first, because these are taste or hard to undo:
- new or renamed characters, factions, lore, tone, art direction, core mechanics, screen layout, pricing
- anything contradicting `docs/DESIGN_INTENT.md`; an acceptance criterion in conflict with an ADR or the gate's time limits; how to split a large issue
- starting a new roadmap phase
- deleting user data or breaking existing saves
- publishing, deploying, spending money, contacting anyone

Ask as: 2-3 options, one line of consequence each, one recommendation. Show a mockup or sample when the choice is visual. Continue on unaffected work while waiting.
Everything else proceeds without asking.

## 7. Git and multi-agent coordination
| topic | rule |
|---|---|
| isolation | one agent per working tree; `git worktree add ../<repo>-<agent> -b <agent>/<topic>`; prefixes `claude/`, `agy/` |
| who is active | `git worktree list` and `git branch -a --no-merged main`; if another branch touches the same module, pick other work or tell the operator |
| commit | each unit that passes the fast gate; conventional message stating behavior and reason. `.githooks/pre-commit` runs the gate if this content has not passed yet, and refuses a commit of only part of your changes |
| push | the topic branch at end of session, so the other agent can see it |
| land | when required review passed and no approval is pending; `python3 scripts/land.py`, or a pull request if the operator asks for one |
| ownership | edit, revert, and delete only your own branches and uncommitted changes |
| crate locks | never edit the same crate across two agents concurrently; declare locked crates per GitHub issue (e.g., `crates/sim` locked by Claude while Antigravity works in `data/` or `docs/`) |
| issue gate | work one GitHub issue at a time per agent; once Rust code exists, no issue closes or hands off until `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` pass (enforced by `scripts/verify.py`) |

Landing: update `docs/STATE.md`, commit, run `python3 scripts/land.py` from the topic checkout. It merges main in, runs the full gate, advances main without rewriting history, deletes the branch, and works with or without a remote. If it stops, do what its message says and run it again; do not finish the steps by hand.
Pull request: no hook sees a merge on GitHub, so merge `origin/main` in, run the full gate on that exact commit (`python3 scripts/verify.py --if-changed`, plus `python3 scripts/verify.py --perf --if-changed` when work touches hot paths, rendering, or build profiles), push it, and give its hash in the PR. When the operator says to merge, name the hash, so that GitHub refuses if the branch moved: `gh api -X PUT repos/<owner>/<repo>/pulls/<n>/merge -f sha=<hash>`. If main moved since, start again with the merge.
Afterwards this checkout is on main or detached at it. Start the next task with `git switch -c <agent>/<topic>`; remove a worktree only from a session running elsewhere.

## 8. Local models (optional)
- Suitable: high-volume text or fixtures with a schema validator (names, barks, filler records), using models up to about 16B through Ollama.
- Unsuitable: planning, code, tests, review, balance judgment, canon-sensitive writing. Small models return plausible but wrong critique that costs more to check than it saves.
- Validate every record by schema, sample 10 by reading, discard invalid ones. After one failed retry, or if Ollama is not running, write the content directly and mention it.

## 9. Done means
Fast gate passes (full gate when landing; `--perf` for hot-path, rendering, or build-profile work), behavior observed running rather than inferred from code, work committed, docs in section 1 current, processes you started stopped.
Work on rules or screens: go through the first five weeks on Earth as a player, use the new feature in them, and explain every jump in the top bar. The full tier's `app-ignored` stage covers `first_five_weeks` (orders in `opening()`) and `capture_screens` (`crates/app/src/ui/tests/capture/mod.rs`), so do not rerun them manually unless you need day-by-day output (`cargo test -p app first_five_weeks -- --ignored --nocapture`) or specific screenshots (`CAPTURE_SCREENS=...`).

When you cannot launch the runtime (run line says `operator-launched`, or launch needs a GUI, login, or device you lack):
1. Prove what you can without it: gate, headless simulation, syntax and reference checks, logs from the last operator run.
2. Give the operator at most 5 numbered steps, each with the button, key, or flag that does it, its expected result, and the log or screenshot to send back. Find that button, key, or flag in the code first: what the app cannot do, such as loading a save, is no step. Batch checks from several changes into one session.
3. Record them in STATE `awaiting_operator` and report "built, not yet seen running". Never describe an unobserved result as observed.
4. Continue: this does not block landing or other work, except for changes to save formats, which wait for the operator's result.

## 10. Tools other than Claude Code
Before editing a file, read any `.claude/rules/*.md` whose `paths:` matches it. For review, follow `.claude/skills/critic-loop/SKILL.md`, light mode unless the change is high-stakes, giving each critic file in `.claude/agents/` to a fresh-context agent.

## 11. Mandatory Handoff Protocol
At the end of every completed issue or milestone, update `docs/STATE.md` (and `docs/DECISIONS.md` if any spec or architecture judgment call was made), confirm the required gate tiers pass, and end your response with a **Next-Step Handoff Block**:
1. **Completed:** Issue `#`, verified gate tiers, and any operator-only steps (matching the `critic-loop` report).
2. **Next Issue:** Issue `#` and title (respecting dependencies).
3. **Recommended Agent & Model:** Pick explicitly between **Gemini** (Antigravity) or **Claude** (Claude Code or Antigravity Claude) and specify a model tier (high-reasoning vs. fast/lightweight) with a 1-sentence rationale avoiding heavy-model quota on simple data/docs work.
4. **Ready-to-Paste Next Prompt:** A self-contained prompt referencing the exact GitHub issue `#`, crate lock, relevant governance docs, and acceptance criteria.
