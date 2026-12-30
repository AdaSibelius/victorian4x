---
paths:
  - "crates/sim/**"
  - "crates/defs/**"
  - "data/**"
---
# State and data hashes
- No test pins a hash. Tests compare two runs (repeat, replay, save and load), so a red one means lost determinism: fix the code. Never add a pinned hash; it only proves that the code does what it does.
- `docs/STATE.md` records the one baseline, for the shipped map. Reprint both hashes with `cargo run --release -p cli -- --years 1 --seed 42`, about a minute.
- The data hash changes with any value in `data/` or shape in `defs::Defs`, but not with comments or layout.
- The state hash may change only if rules, data, or the shape of `sim::State` changed on purpose. After a refactor, a speedup, or work on `runner`, `app`, or docs, a new state hash is a regression: bisect it.
- The commit that changes behavior names the change and its reason. The new baseline goes into STATE with the usual overwrite before landing, and never serves to explain away a hash that nobody expected.
- Fixtures in `crates/sim/tests/fixtures/` stand for files that players have. Never regenerate one; a new save version adds its own.
