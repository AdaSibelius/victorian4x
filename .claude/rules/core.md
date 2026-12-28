---
paths:
  - "crates/sim/**"
---
# Core logic
- Signature shape: `(state, input, deps) -> { state, events }`. Clock, randomness, and ids arrive through deps so runs replay.
- Return a typed rejection for invalid input. Throw only for broken invariants, naming the invariant id from ARCHITECTURE.md.
- Tunable numbers go in content data, so balance changes need no code edit.
- Refer to entities by id, not by nested object; nested copies fall out of sync and break saves.
- Changing a persisted shape: version bump, migration, and old-version fixture in the same commit.
