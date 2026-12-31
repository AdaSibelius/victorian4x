# STATE
Snapshot, not a log. Overwrite fields; history is in git.

focus: "#50, the balance pass, and beside it #61, the long lists on Earth: #69 (F1, F3) is done, #70 and #71 are left."
phase: Phase 2 — World Scale & Depth (active)
active_locks: "none"
next_issue: "#70 — Grouped Tables, Part B: F2, F4, F5, and F6; beside it #50 — Balance Pass: Employment, Economies, Budgets, and Historical Shares"
next_step: "#70 (Claude, high-reasoning): give the four screens groups of `ledgers/grouped.rs` and pass `list` to their tables; groupings are approved, ADR-082 has the rules. #50 (Claude, high-reasoning): before any change to data, the operator approves the historical numbers with their sources and the target ranges, and settles two conflicts found with AGENTS.md section 2: #50 wants targets to hold for each of 20 seeds, ADR-064 for their average; and it wants each country checked until 1914 in the stability stage, but ADR-066 item 7 rules out 78 years on Earth (about 2 hours a campaign, a stage has 9 minutes). Check also whether it has to be split."
awaiting_operator: |
  `F12` at or below 8.3 ms with `F2` open on World, and with `F3` on World, "Nothing" under "Group by", sorted by price (built, not yet seen running on macOS); and the decision on ADR-054 on-demand snapshots.

## Last Completed
- #69, first part of #61: `F1` and `F3` open with one row for each group through one shared table; `F3` groups by good, place, or nothing; a sorted table keeps its order until the next snapshot, so `F3` on World sorted by price takes 1 ms a frame instead of 390 (ADR-082). No change to saves or hashes.
- #64 part D: before an issue starts, its acceptance criteria are compared with the ADRs and the time of their proof is estimated; an issue with more than about three systems is split first; the operator decides on conflicts and splits (`AGENTS.md` sections 2 and 6; PR #68). Text only.
- #64 part C: the full gate has a war of seven countries on Earth with no day of 12 s or more, and the first five weeks as the operator played them, day by day; `capture_screens` writes any screen at 1440×900 and 1280×720; rules for operator steps and numeric review criteria (ADR-081; PR #67). No change to rules, saves, or hashes.
- #64 part B: with `--if-changed`, a change to docs keeps the pass of all stages; all fast tests take 15 s instead of 56 s and none moved; stages out of time leave nothing running; `cli --measure` and `scripts/compare.py` measure campaigns and compare commits (ADR-080; PR #66). No change to saves or hashes.
- #64 part A: `pre-commit` refuses what has not passed the fast gate, hooks turn on by themselves, the PR route is in `AGENTS.md` section 7, and compiling and full-size tests have stages of their own (ADR-079). The operator declined a GitHub Actions workflow. No change to saves or hashes.
- #19: forces of 1836, crises between two sides with conferences and deals, spheres, customs unions, partitions, debt service, gunboats, exhaustion, naval rivalry, `F10` page Concert, save version 14 (ADR-074 to ADR-078; PR #62). A refused offer comes back only when something changed. A company rescued without end no longer turns money into NaN. The deep review stopped after two rounds with one open point, the first row on the small map below. The operator saw the Concert page, a demand, a conference, and a deal work on macOS on 30 Dec 2026. The app cannot save or load yet, so save version 14 is proven by tests only.
- After #19: land that changes hands no longer makes interest groups judge the first, empty market week, and great powers are ranked by their jobs until wages are paid.
- 1-year Earth CLI hashes with #19: state `c75e355e63da3de8a785a6f595d5d46b44506eafc5e6180bd1cfdcfc3b8b8c5e`, data `c42f9dcc982ef8af502f8feac36cec4ebb431c16c72dc48157683a2a82637620`; both changed on purpose (new rules and forces).
- #58: alerts by kind of problem on `F1`, in the top bar, in the event log, and for the sound; foreign pacts hidden unless asked for (ADR-073; PR #60). No change to saves or the state hash.
- #18: 43-tech 4-era (1836–1914) tech tree (`TechDef.era` 1–4), 35-component naval/army catalog, 26 Era 2–4 Earth production methods, `data/governance.ron` era laws/schools/bonuses, save v13 migration + `save_v13.bin` fixture, 20-seed 78-year Era 4 & anti-deflation suite (ADR-072).
## Open problems
| problem | impact | evidence |
|---|---|---|
| F8 says nothing about a bankruptcy | Only event log does, and "Lenders ask for" shows a rate while nobody lends | Review of #46; `crates/app/src/ui/ledgers/budget_panel.rs` |
| "Excise" in what people live on always opens comforts rate | Wrong for people who paid necessities excise | Review of #46; `crates/app/src/facts/behind.rs` |
| A full-size week takes ~0.41 s on M5 Pro (~1.6 s on Linux) | Speeds 4–5 run slower than labeled on full Earth map | ADR-053; `cli --years 1` (86.7 s on Linux) |
| A full-size snapshot still holds ~1.31M figures | Speed 3 drops behind; dropping last Arc copy costs ~50 ms in container | ADR-054; awaits operator decision on on-demand snapshots |
| Transit pacts double full-size market day time | 150 transit pacts lift market day from 1.4 s to 2.5 s in container | Benchmark comparison, weeks 5–6 |
| A slow market day is not made up for | Pacer drops delay; quiet days still wait full interval | `Pacer::ticked` in `crates/runner/src/pacing.rs` |
| More people stay on land by 1914 than in history | Industry grows too slowly; deferred to `#50` balance pass | ADR-058; 20-seed slice runs |
| An idle France or Prussia misses `#41` slice targets | Slice targets tuned for idle Britain; full-Earth 1914 balance belongs to `#50` | 20 seeds each on `data/north_atlantic/` |
| Most prices rest near 63%–80% of base with lump spikes | Two-week trader stock vs one-week price formula | Sales-weighted price telemetry |
| Before first market day, pops show without a living | Opens ~95% idle until day 7 (`crates/app` display) | Operator screenshot of 1 Jan 1836 |
| Untraded goods at a node show base price | Displays base price as if traded (`crates/app`) | Inspection of market ledger |
| In the first five weeks an idle Britain falls from a living standard of 10.0 to 1.6 on 8 Jan and 6.5 by the end of the month, and unrest jumps from 0% to 25% on 1 Feb | Living has no meaning before the first market day. By February prices are 23% up, and every interest group takes 3 to 4 points off for its real wages at the first count. Belongs to `#50` | `first_five_weeks` in `crates/app`, seed 42 |
| Spain takes the place of Japan as a great power on 29 Jan 1836 | The two stand close, and the list on `F10` changes in the first month | The same test; belongs to `#50` |
| Text runs into other text: the designer into Saved Designs on `F9`, a side of many countries into its score on `F10` Concert; at 1280×720 the top bar takes four rows instead of two | Hard to read, and `MIN_WINDOW_SIZE` promises one row of buttons | `capture_screens`; for `F10` from a save in the war of `crates/cli/tests/earth_war.rs` |
| Country names and link badges just outside of the view may crowd its edge on small maps | Place names are left out there, these are not | Review of #47; `crates/app/src/ui/map/annotate.rs` |
| Rivals never subsidize companies or grant charters | Only players use these two levers | `crates/sim/src/ai/`; belongs to the balance pass `#50` |
| Rivals act deterministically across seeds | France issues first demand on same date across seeds 0–19 | 20-seed telemetry |
| Prussia ends deeper in debt since #19: 1.26 instead of 1.20 years of revenue with an idle Britain | 2 of 80 campaigns miss a target, which the rule now allows. One is an idle France with one province that holds 28 weeks of spending instead of 20. Belongs to `#50` | ADR-064; seeds 0–59, 1866–1914 |
| Yards and arsenals on Earth are staffed at 3–10%, and arms are scarce | Rivals want more forces than they can build; orders wait for materials | #19, `data/`; belongs to `#50` |
| First demands on Earth come only in winter 1841 | Rivals need years of peace, and trade pacts with nearly everyone keep relations good | Three seeds, 1836 to 1844. Earth after that is untested: the operator dropped campaigns of 78 years there (ADR-066 item 7) |
| Forces of 1836 are rounded from common knowledge, without a source for each country | Weights of great powers are approximate (Japan is one, Prussia is not) | `scripts/earth/forces.py`; belongs to `#50` |
| The small map has no crises with nobody played | Its three rivals sign pacts and stand about as strong as each other; crises show on Earth, or with an idle Britain | 20 seeds, 1836–1914, same before #19; belongs to `#50` |
| The side that made the first demands can give in by the rules, but has no button for it | A player who started a crisis can only offer a deal | Review of #19; `demands_panel.rs` in `crates/app` |
| `F3` on World, grouped by nothing and sorted, takes 25 ms in the first frame of each game day; `F2` and `F4`–`F6` still sort in every frame | One late frame a day in the first case; the second belongs to `#70` | ADR-082; release build in the container |
| No save/load, country picker, or seed picker UI | Requires `--play` CLI flag; start screen needs operator approval | `crates/app/src/app.rs` |

## Deferred
| item | reason |
|---|---|
| Move optional `economy/governance/military/diplomacy/ai.ron` to required | Needs `crates/defs` fallback removal |
| On-demand snapshot figures (only on-screen measures) | Awaits operator approval (changes `crates/defs`, `crates/app`) |
| Unused workspace dep `rand`; build time per link mode | `Cargo.toml` outside `#16`/`#17` locks |
| Full-Earth 1914 balance & historical 1836 debts | Deferred to `#50` per ADR-061 and ADR-066 |
| `crates/runner/Cargo.toml`: a comment says `stability` stage, now `full-size` | Outside the locks of #64 |
| Splitting `crates/sim` into crates | `cargo check` of it takes 11 s, and its parts share `State`, whose internals would become public. Worth it once checks slow the fast gate past its 30 s, or two agents often need the crate at once |
