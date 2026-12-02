# AGENTS.md

The estate's testing-rigor kit (roadmap Part 7 R-1): executor probes,
waker contexts, and poll assertion helpers for async tests — the
patterns estate tests kept copy-pasting, as one shared leaf.

## The contract
- **Test-side tooling**: this kit is a dev-dependency by design; it
  runs on std and panics are the failure signal (that is the contract,
  not a posture gap).
- **No executor dependency**: the probes drive futures directly
  (noop waker + yield loop) — runtime-portable like pipe-async.
- **Deterministic**: probes never wake from real timers; every
  progress path is yield- or thread-driven, so tests stay replayable.
- **L0 leaf**: zero estate dependencies. Tier-A lints, no unsafe.
- No oracle.rs: the tooling IS the reference implementation (the
  oracle-first contract applies to algorithmic crates, not to the
  test harness itself).
