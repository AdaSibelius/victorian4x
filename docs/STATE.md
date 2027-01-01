# STATE — snapshot, not a log. Overwrite fields; history is in git.

focus: "#81 is complete. The balance pass goes on with #86 (starting debts) and then #82. Beside it #76 (Start Screen and Save/Load) and #78 (Earth Speed Part B)."
phase: Phase 2 — World Scale & Depth (active)
active_locks: "none"
next_issue: "#86 — starting debts of 1836, save v15, before #82 (Balance Pass #50, last part). #87 (armies) and #88 (navies) wait for a design decision."
next_step: "#86 needs the operator to choose how much of the historical debts counts; its save v15 is also the place for the chance of abolition, a constant in `crates/sim/src/ai/reforms.rs` since #81 (ADR-091). #76 (`crates/app`, `crates/runner`) needs mockups approved before code; #78 awaits operator approval on ADR-054 on-demand snapshots."
awaiting_operator: "On macOS, built but not yet seen running there: (1) `F12` stays at or below 8.3 ms with `F2` open on World, and with `F9` open; (2) the top bar has two rows in the smallest window; (3) `F9` shows designer, saved designs, yards, and fleets without overlaps; (4) on 1 January `F6` has \"–\" under No living and `F3` has \"untraded\" for every price, and both have numbers from 7 January on. Also the decision on ADR-054 on-demand snapshots (#78)."

## Last Completed
- #81 (ADR-091): on the small map work, land, living standards, and transport until 1914 meet approved averages (60 seeds: Britain has 50% in industry instead of 33%, and nobody's living standard falls by more than 13%). On Earth stores open with goods, so unrest on 1 February is 2.7% instead of 20.2%; works keep at least 90% of their staff for three years; armies get 99% of their arms. Rivals end serfdom and slavery by chance. 1-year Earth CLI hashes (changed on purpose): state `32e19cfd5c16a1f30970c73ca1347dfcd2534e43800a36b992054c246ff3163b`, data `8c30e2273cb02d8c31dbe244d8fa579e7e91f982d44eeb839b640d4263ab4547`. No change to saves.
- #80 (ADR-089, ADR-090): armies of 1836 follow a table of sourced head counts (`scripts/earth/sources/`), Prussia is a great power, and Spain no longer replaces Japan in January 1836 (20 seeds). Shipyards have 17% of their staff in the first week instead of 5%, arsenals 20% instead of 7%. 1-year Earth CLI hashes (changed on purpose): state `edce2f7bf9a6e490691cf465d33c0660c61eb01b23f0f5f17a2ac810c87e9abc`, data `360fcaf753bf673021b5269d454203492fe53554fe8944ae7f5ac60045eb3c4d`. No change to saves.
- #79 (ADR-088): the seed decides when rivals look for treaties and make demands; half a week of sellers' stock no longer lowers a price, normal prices are 90% of base, and wages follow; trade pacts give 2 points of relations instead of 10. First crises on Earth come between September 1836 and September 1838 (20 seeds) instead of in December 1841. No change to saves, `data/`, or `crates/app`. 1-year Earth CLI hashes (changed on purpose): state `f291ca1a986599f447fd2f50faeb0f35f1690875a19e6cef524a240d778aeca6`, data `9eb1f52de8aa2f6ffc4cf4ee41f58e30b795ea2fa8c5b31745a55de27bd22632`.
- #77 (Earth Speed, Part A; ADR-087): cut `full_size/weekly` from `2.0493 s` to `1.3838 s` (`-32.5%`), `weekly_150_transit_pacts` from `3.9116 s` to `2.5392 s` (`-35.1%`), `perf-cli` week from `2.031 s` to `1.386 s` (`-31.8%`), and 1-year Earth `cli --years 1 --seed 42` from `149.340 s` to `39.823–41.030 s` (`-72.5%` to `-73.3%`, 9 days/s) with bit-identical hashes. Fixed `Pacer::ticked` bounded catch-up (`CATCH_UP_DAYS = 6`, `MAX_CATCH_UP = 2 s`) and `outruns_ui()`, and removed unused `rand` from `Cargo.toml`. No changes to `crates/app`, `crates/defs`, `data/`, or saves.
- #75: six cases in which a screen said more than it knew, on `F8`, `F3`, `F1`, `F6`, `F10`, the map, and in the Inspector (ADR-086). No change to rules, `data/`, saves, or hashes.
- #71, last part of #61: top bar in two rows, `F9` and `F10` Concert without overlaps, `F5` with every column, and one set of words, colors, and widths (ADR-085). `capture_screens` now fails on covered text, shortened numbers, and cut-off columns. No change to saves or hashes.
- Gate scoping & `--perf` tier (ADR-084): per-stage `inputs` tree hashing (excluding `.md`) with local/`origin/main` ancestor skipping, dropped `build`, `--workspace --bin app` unification (saved `47.6 s`), `stability` `timeout: 900`, dedicated `--perf` tier (`perf-bench`, `perf-cli`, `perf-runner`, `perf-app` with `--test-threads=1`), dropped `emath`/`ecolor` dev overrides, hook/critic/rule hygiene, and `#50` rows moved to GitHub issue `#50`. No change to rules, `data/`, saves, or hashes.
- #70, second part of #61: `F2` (on World), `F4`, `F5`, and `F6` open with one row for each group too, through one flow shared with `F3`; "Nothing" keeps the flat list; sorted lists keep their order until the next snapshot, and no column is cut off at 1440×900 (ADR-083). No change to saves or hashes.
- #19: forces of 1836, crises, conferences, deals, spheres, customs unions, partitions, debt service, gunboats, exhaustion, naval rivalry, `F10` Concert, save v14 (ADR-074–078; PR #62; Concert seen on macOS 30 Dec 2026; save v14 test-only until save/load UI).
## Open problems
| problem | impact | evidence |
|---|---|---|
| A full-size week takes `1.384 s` on Linux (`2.539 s` with 150 transit pacts; was `2.049 s` / `3.912 s`) | Speeds 4–5 still run slower than labeled on full Earth map | ADR-053, ADR-087; `cli --years 1` (`41.0 s` on Linux) |
| A full-size snapshot still holds ~1.31M figures | Speed 3 drops behind; dropping last Arc copy costs ~50 ms in container | ADR-054; awaits operator decision on on-demand snapshots |
| Japan, closed to the world, threatens Hawaii in every campaign, and no crisis on Earth became a war | Implausible target; other targets are plausible | `cli --measure --years 3 --seeds 0-7 --play nobody`: first crisis Sep 1836 to Apr 1838, 4 to 6 a campaign; the same with the data before ADR-089 |
| The Inspector shows "Demand against supply" without effect while stock is within the usual reserve | A player may wonder why stock does not lower the price | ADR-088; needs a word in `crates/app/src/facts/` |
| `F3` on World, grouped by nothing and sorted, takes 14 ms in the first frame of each game day, and 29 ms by price, which also looks up whether each good is traded | One late frame a day | ADR-082, ADR-086; optimized build in the container |
| No save/load, country picker, or seed picker UI | Requires `--play` CLI flag; start screen needs operator approval | `crates/app/src/app.rs` |
| 3 balance-pass items (AI subsidies/charters, Prussia debt, small-map crises) | Tracked under `#50` balance pass, for #82 | https://github.com/AdaSibelius/victorian4x/issues/50#issuecomment-8257279966 |
| Every country on Earth has far more ore mines than its smelters need (one mine feeds six levels), and idle arsenals, which the operator accepted | Mines hire in the first months only to fill their stores | ADR-091; mended for Russia only |
| Where serfdom ends, employment doubles within 15 months (Russia, seed 4, from 17% to 37%) | A reform in one country outweighs years of growth | ADR-091; for #82 |
| "Living std" opens at 10.0, which assumes that all basic needs are met, and the first count on 8 January says 2.3, since no freight has run yet | It looks like a collapse in the first week | ADR-091; needs a word or a "–" in `crates/app` |

## Deferred
| item | reason |
|---|---|
| Move optional `economy/governance/military/diplomacy/ai.ron` to required | Needs `crates/defs` fallback removal |
| On-demand snapshot figures (only on-screen measures) | Awaits operator approval (changes `crates/defs`, `crates/app`) |
| Build time per link mode | `Cargo.toml` tuning outside `#77` scope |
| Full-Earth 1914 balance & historical 1836 debts | Deferred to `#50` per ADR-061 and ADR-066; debts are #86 |
| Splitting `crates/sim` into crates | `cargo check` of it takes 11 s, and its parts share `State`, whose internals would become public. Worth it once checks slow the fast gate past its 30 s, or two agents often need the crate at once |
