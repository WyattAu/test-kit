# Quickstart

## How do I add test-kit?

As a dev-dependency — it is designed for test code only:

```sh
cargo add --dev test-kit
```

## What does a test look like?

```rust
use test_kit::busy_block_on;

let out = busy_block_on(async { 1 + 1 });
assert_eq!(out, 2);
```

No runtime, no attribute macro, no executor choice: `busy_block_on` polls the future on the current thread with a deterministic noop waker and a yield loop until it completes.

## How do I assert poll outcomes?

```rust
use test_kit::{assert_ready, assert_pending};

assert_ready(|| async { 42 });        // completes immediately
assert_pending(|| async { loop { std::future::pending::<()>().await } });
```

An `assert_ready` on a pending future, or the reverse, fails the test with the value or wake evidence in the message.
