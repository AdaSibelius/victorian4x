---
name: critic-loop
description: Builder, Critic, Reviser, Verifier loop with fresh-context critics, a frozen pass/fail rubric, and hard quota caps. Use once per branch before landing a new feature, system, or screen; for any boundary or saved-data change; or when the operator says review, polish, critique, or make it good. Not for fixes, small tweaks, docs, or config.
argument-hint: "[deep] [goal, or empty to review the current branch]"
---
Goal: $ARGUMENTS
If empty, take the goal from the current branch's commits and conversation. Run to completion without check-ins; the only reasons to ask are AGENTS.md section 6.

You are builder and reviser. Critics are fresh subagents that see files, not your reasoning.

## Mode and limits
`deep` when the arguments start with "deep" or the diff changes a boundary, shared contract, or saved-data format. Otherwise `light`.

| limit | light | deep |
|---|---|---|
| critic rounds | 2 | 3 |
| task criteria | 3-5 | 3-7 |
| code-critic model | sonnet | opus in round 1, sonnet in rechecks |
| artifact-critic model | sonnet | sonnet |
| verifier runs (haiku) | 0; the gate at landing covers it | up to 2 |
| subagent runs in total | 4 | 8 |

Pass `model: opus` on the Agent call only in deep round 1. Do not raise a model, switch light to deep midway, or add runs to get past a fail.
A partial reply from a turn limit: resume that critic once to finish its table; this counts as a run.

Plateau, checked after each round from round 2: halt when the number of fails did not drop, or the same criterion failed two revisions in a row. More rounds then trade one defect for another.

## 0. Rubric (before building; if code exists, before reading it critically)
Folder: `.review/<topic>/` (gitignored). Write `rubric.md`:
```
goal: <one sentence, operator's words>
base: <commit before the work>
| id | critic | passes when | on base | evidence file |
| R1 | code, artifact, or operator | <observable yes/no condition> | <measured value, or n/a> | <diff.patch, artifacts/name.png, artifacts/sim.json> |
```
- Two people looking at the evidence should give the same answer. Replace "looks good" with "health bar is visible against the light and dark map".
- Balance: give numeric ranges and seed count here, before running the simulation.
- Every numeric criterion: write the value on the base commit under `on base` before freezing. For simulation-balance and campaign-outcome criteria, measure with the same seeds and years (`scripts/compare.py <base>` leaves the campaigns of both sides in `target/compare/`). Other numeric criteria (UI counts, frame timings, static checks) record the base value directly or `n/a` without running `scripts/compare.py`. If the base misses it and this work is not meant to change that, no round can pass: reword or drop it now.
- Visual: name the screens, viewport sizes, and empty, error, and extreme states to capture.
- Use `operator` for conditions only the operator can observe (AGENTS.md section 9). Critics skip them; they become numbered steps in the report and never count as passed.
- Do not repeat the critics' standing criteria.

Record `shasum -a 256` of the file. The rubric is now frozen; a better idea found later goes to the final report.

## 1. Build
Implement, then run the fast gate until it passes; the loop breaker applies. Commit.

## 2. Evidence, into `r<N>/`
| file | how |
|---|---|
| `commit.txt` | `git rev-parse HEAD` |
| `diff.patch` | `git diff <base> HEAD` |
| `verify.log` | output of `python3 scripts/verify.py --fast --if-changed` during intermediate critic rounds (replaced by the full tier in step 4 when no fails remain) |
| `artifacts/*.png` | copies from `target/captures/`, which `capture_screens` fills with the real theme at both review sizes (`crates/app/src/ui/tests/capture/mod.rs`): same screens and state each round so images compare. Use `CAPTURE_SCREENS="..."` when only specific screen PNGs are needed mid-loop; do not manually re-run `first_five_weeks` or full `capture_screens` when the full tier's `app-ignored` stage covers them |
| `artifacts/*.json`, `*.md` | simulation output, content samples |
| `changes.md` | from round 2: per failed id, what changed, or `dispute: <fact with file:line>` |

Capture from the running app, or use screenshots and logs the operator supplied for this commit. Do not stage or mock a capture. Check that each evidence file named in the rubric exists and opens; a blank capture wastes a round.

## 3. Critics
Spawn in parallel, and wait for both:
- `code-critic` when the diff contains code
- `artifact-critic` when `artifacts/` is not empty

Prompt, complete: `Review folder: <absolute path>. Round: <N>.` Add no summary, defense, or hint. Start a new subagent each round instead of resuming, so it does not defend its earlier verdict.
Save replies unedited to `r<N>/verdict-code.md` and `r<N>/verdict-artifact.md`.

## 4. Decide
| result | next |
|---|---|
| no fails | run the full tier once (`python3 scripts/verify.py --if-changed`, plus `python3 scripts/verify.py --perf --if-changed` for hot-path, rendering, or build-profile work) and save its output to `r<N>/verify.log`. If it fails, treat as a fail and go to step 5 (or step 7 if no rounds remain). Only once it passes: light: report. deep: step 6 |
| plateau, or fails in the last allowed round | step 7 |
| fails remain | step 5 |

## 5. Revise
Fix only failed criteria, by cause. Leave notes and passing areas alone; edits outside the fails are the main source of oscillation. Dispute a fail only with a fact the critic missed. Run the fast gate, commit, return to step 2 with N+1. Re-run both critics if the revision touched both code and output; otherwise re-run the affected one and copy the other verdict forward.

## 6. Verify (deep only)
Spawn `verifier` with: review folder, round, base commit, rubric hash. On `rejected`, fix the cause, commit, and repeat from step 2 if a round is left; otherwise go to step 7.

## 7. Halt
Return to the committed round with the fewest fails, using a new commit rather than a history rewrite. Do not land. Do not start another loop on the same goal without the operator.

## Report to operator
- Outcome: passed, or halted and why; mode and number of subagent runs used.
- What changed, in behavior terms; attach or name the final screenshot.
- Halted: each remaining fail in plain words, with options and a recommendation.
- Critic notes worth a decision, at most 3.
- What only a human can judge (feel, fun, sound), as numbered steps to try.
