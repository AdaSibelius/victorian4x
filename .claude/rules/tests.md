---
paths:
  - "tests/**"
  - "crates/*/tests/**"
  - "**/*.{test,spec}.*"
  - "**/test_*.py"
---
# Test files
- Name each test as the behavior it protects: "expired save migrates without losing inventory".
- Arrange through the public entry point in ARCHITECTURE.md section 1; reaching into internals makes refactors look like bugs.
- State where a non-obvious expected number comes from in a short comment (spec line, hand calculation).
- One seed is an anecdote. For generated or balance behavior, assert the invariant across at least 20 fixed seeds and print the failing seed.
- Keep each test under 1 second; put long simulations in a separate gate stage: `test = false` in `Cargo.toml` and a stage that names them, or `#[ignore]` in `crates/app`, where the stage `app-ignored` runs non-`frame_budget` ignored tests (`--skip frame_budget`). Wall-clock, memory, and benchmark checks live in the `perf` tier (`python3 scripts/verify.py --perf`: `perf-bench`, `perf-cli`, `perf-runner`, `perf-app`). Times of a test binary, one test after the other: `RUSTC_BOOTSTRAP=1 <binary> --test-threads=1 -Z unstable-options --report-time`, run in its crate's folder.
- Run `python3 scripts/verify.py --perf` (or `--perf --if-changed`) only for changes touching simulation hot paths, routing/freight, snapshot projection/history, map spatial/LOD rendering, ledger grouping/sorting/virtualization, or `Cargo.toml` build profiles — not on unrelated PRs. macOS Metal GPU `<= 8.3 ms` p95 frame-time checks (`F12`) go to `docs/STATE.md` under `awaiting_operator` (`AGENTS.md` section 9) rather than triggering Linux `--release` builds on unrelated PRs.
- Measure campaigns with `cli --measure` (many seeds, changed rules, saves, slow days, as JSON) and `scripts/compare.py <commit>`, not with programs of your own.
- A target of the `stability` stage breaks: run `python3 scripts/compare.py <commit before your change>` first, with at least 60 seeds for each country played (its default). Budget limits react to almost any change by moving misses to other seeds. Change code only if averages or the number of misses really moved. Otherwise stop and report the comparison: the gate stays red until the operator decides about the target.
- Fixtures: smallest input that shows the behavior. Save-file fixtures are immutable once shipped.
