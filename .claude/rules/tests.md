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
- Keep each test under 1 second; put long simulations in a separate gate stage.
- Fixtures: smallest input that shows the behavior. Save-file fixtures are immutable once shipped.
