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
