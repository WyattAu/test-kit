# test-kit

Testing-rigor kit for the estate (roadmap R-1): async executor probes
and poll assertion helpers — the patterns estate async tests kept
copy-pasting, as one shared dev-dependency leaf.

```rust
use test_kit::busy_block_on;

let out = busy_block_on(async { 1 + 1 });
assert_eq!(out, 2);
```

Runtime-portable (no executor dependency), deterministic (noop waker +
yield loop), std posture. Dev-dependency by design.

## Async task-size recipe

ASYNC-STANDARD (AS-1..AS-10) budgets a future by task class: hot path
(T3) at most 256 B, service (T2) at most 4 KiB, control plane (T1)
records the measured size. test-kit supplies the measuring half of the
loop:

1. **Measure** the unpolled future: `future_size_bytes(&fut)`.
2. **Set the budget** in REQUIREMENTS.md next to the MS-1 tier (AS-1).
3. **Assert** it in a test: `assert_future_size_at_most!(fut, BUDGET)`
   (AS-2: build the future, measure it, drop it without polling).
4. **Probe spawn cost** with `count_polls(fut, budget)`: polls to
   `Ready` under the noop context, a deterministic proxy for the
   executor work one spawn implies.

```rust
use test_kit::assert_future_size_at_most;

let fut = handle_request(&req);
assert_future_size_at_most!(fut, 256); // T3 hot path: four cachelines
```

Measured shapes (x86_64, debug profile, `cargo test --test task_size --
--nocapture`):

| shape | bytes | polls to ready |
|-------|------:|---------------:|
| `async { 1u8 }` | 1 | 1 |
| `async fn([u8; 64], u64)` | 160 | 1 |
| `Box::pin(async fn)` | 8 | 1 |
| join(two async blocks) | 4 | 1 |
| select(first-ready) | 24 | 1 |

The `async fn` row is the AS-4 lesson: 72 bytes of parameters held
across one await become a 160-byte future (the state machine keeps the
pre-await and post-await states). The box row is the AS-3 trade: one
pointer on the stack in exchange for an allocation and an indirect call
per poll.

