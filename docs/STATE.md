# STATE — snapshot, not a log. Overwrite fields; history is in git.

focus: "#50, the balance pass, and beside it #61, the long lists on Earth: #69 and #70 (F1 to F6) are done, #71 is left."
phase: Phase 2 — World Scale & Depth (active)
active_locks: "none"
next_issue: "#71 — Look and Top Bar; beside it #50 — Balance Pass: Employment, Economies, Budgets, and Historical Shares"
next_step: "#71 (Claude, high-reasoning): before building, the operator approves a mockup of the top bar and of every screen whose layout changes. #50 (Claude, high-reasoning): before any change to data, the operator approves the historical numbers with their sources and the target ranges, and settles two conflicts found with AGENTS.md section 2: #50 wants targets to hold for each of 20 seeds, ADR-064 for their average; and it wants each country checked until 1914 in the stability stage, but ADR-066 item 7 rules out 78 years on Earth (about 2 hours a campaign, a stage has 9 minutes). Check also whether it has to be split."
awaiting_operator: "`F12` at or below 8.3 ms with `F2` open on World (built, not yet seen running on macOS); and the decision on ADR-054 on-demand snapshots."

## Last Completed
- #77 (Earth Speed, Part A; ADR-085): cut `full_size/weekly` from `2.0493 s` to `1.3838 s` (`-32.5%`), `weekly_150_transit_pacts` from `3.9116 s` to `2.5392 s` (`-35.1%`), `perf-cli` week from `2.031 s` to `1.386 s` (`-31.8%`), and 1-year Earth `cli --years 1 --seed 42` from `149.340 s` to `39.823–41.030 s` (`-72.5%` to `-73.3%`, 9 days/s) with bit-identical state/data hashes (`c75e355e...`, `c42f9dcc...`). Fixed `Pacer::ticked` bounded catch-up (`CATCH_UP_DAYS = 6`, `MAX_CATCH_UP = 2 s`) and `outruns_ui()`, and removed unused `rand` from `Cargo.toml`. No changes to `crates/app`, `crates/defs`, `data/`, or saves.
- Gate scoping & `--perf` tier (ADR-084): per-stage `inputs` tree hashing (excluding `.md`) with local/`origin/main` ancestor skipping, dropped `build`, `--workspace --bin app` unification (saved `47.6 s`), `stability` `timeout: 900`, dedicated `--perf` tier (`perf-bench`, `perf-cli`, `perf-runner`, `perf-app` with `--test-threads=1`), dropped `emath`/`ecolor` dev overrides, hook/critic/rule hygiene, and `#50` rows moved to GitHub issue `#50`. No change to rules, `data/`, saves, or hashes.
- #70, second part of #61: `F2` (on World), `F4`, `F5`, and `F6` open with one row for each group too, through one flow shared with `F3`; "Nothing" keeps the flat list; sorted lists keep their order until the next snapshot, and no column is cut off at 1440×900 (ADR-083). No change to saves or hashes.
- #69, first part of #61: `F1` and `F3` open with one row for each group through one shared table; `F3` groups by good, place, or nothing; a sorted table keeps its order until the next snapshot, so `F3` on World sorted by price takes 1 ms a frame instead of 390 (ADR-082). The operator saw it on macOS on 30 Dec 2026, on World too, well under 8.3 ms. No change to saves or hashes.
- #19: forces of 1836, crises, conferences, deals, spheres, customs unions, partitions, debt service, gunboats, exhaustion, naval rivalry, `F10` Concert, save v14 (ADR-074–078; PR #62; Concert seen on macOS 30 Dec 2026; save v14 test-only until save/load UI). 1-year Earth CLI hashes (changed on purpose): state `c75e355e63da3de8a785a6f595d5d46b44506eafc5e6180bd1cfdcfc3b8b8c5e`, data `c42f9dcc982ef8af502f8feac36cec4ebb431c16c72dc48157683a2a82637620`.
## Open problems
| problem | impact | evidence |
|---|---|---|
| F8 says nothing about a bankruptcy | Only event log does, and "Lenders ask for" shows a rate while nobody lends | Review of #46; `crates/app/src/ui/ledgers/budget_panel.rs` |
| "Excise" in what people live on always opens comforts rate | Wrong for people who paid necessities excise | Review of #46; `crates/app/src/facts/behind.rs` |
| A full-size week takes `1.384 s` on Linux (`2.539 s` with 150 transit pacts; was `2.049 s` / `3.912 s`) | Speeds 4–5 still run slower than labeled on full Earth map | ADR-053, ADR-085; `cli --years 1` (`41.0 s` on Linux) |
| A full-size snapshot still holds ~1.31M figures | Speed 3 drops behind; dropping last Arc copy costs ~50 ms in container | ADR-054; awaits operator decision on on-demand snapshots |
| Most prices rest near 63%–80% of base with lump spikes | Two-week trader stock vs one-week price formula | Sales-weighted price telemetry |
| Before first market day, pops show without a living | Opens ~95% idle until day 7 (`crates/app` display) | Operator screenshot of 1 Jan 1836 |
| Untraded goods at a node show base price | Displays base price as if traded (`crates/app`) | Inspection of market ledger |
| Text runs into other text: the designer into Saved Designs on `F9`, a side of many countries into its score on `F10` Concert; at 1280×720 the top bar takes four rows instead of two | Hard to read, and `MIN_WINDOW_SIZE` promises one row of buttons | `capture_screens`; for `F10` from a save in the war of `crates/cli/tests/earth_war.rs` |
| Country names and link badges just outside of the view may crowd its edge on small maps | Place names are left out there, these are not | Review of #47; `crates/app/src/ui/map/annotate.rs` |
| Rivals act deterministically across seeds | France issues first demand on same date across seeds 0–19 | 20-seed telemetry |
| First demands on Earth come only in winter 1841 | Rivals need years of peace, and trade pacts with nearly everyone keep relations good | Three seeds, 1836 to 1844. Earth after that is untested: the operator dropped campaigns of 78 years there (ADR-066 item 7) |
| The side that made the first demands can give in by the rules, but has no button for it | A player who started a crisis can only offer a deal | Review of #19; `demands_panel.rs` in `crates/app` |
| `F3` on World, grouped by nothing and sorted, takes 25 ms in the first frame of each game day | One late frame a day | ADR-082; release build in the container |
| No save/load, country picker, or seed picker UI | Requires `--play` CLI flag; start screen needs operator approval | `crates/app/src/app.rs` |
| 9 balance-pass items (1914 land share, slice targets, early living/unrest, Spain/Japan GP swap, AI subsidies/charters, Prussia debt, yard staffing, 1836 force sources, small-map crises) | Tracked under `#50` balance pass | https://github.com/AdaSibelius/victorian4x/issues/50#issuecomment-8257279966 |

## Deferred
| item | reason |
|---|---|
| Move optional `economy/governance/military/diplomacy/ai.ron` to required | Needs `crates/defs` fallback removal |
| On-demand snapshot figures (only on-screen measures) | Awaits operator approval (changes `crates/defs`, `crates/app`) |
| Build time per link mode | `Cargo.toml` tuning outside `#77` scope |
| Full-Earth 1914 balance & historical 1836 debts | Deferred to `#50` per ADR-061 and ADR-066 |
| Splitting `crates/sim` into crates | `cargo check` of it takes 11 s, and its parts share `State`, whose internals would become public. Worth it once checks slow the fast gate past its 30 s, or two agents often need the crate at once |
