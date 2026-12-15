# API

## What functions does test-kit expose?

| function | purpose |
|---|---|
| [`busy_block_on`](https://docs.rs/test-kit/latest/test_kit/fn.busy_block_on.html) | drive a future to completion on the current thread, deterministically |
| [`poll_once`](https://docs.rs/test-kit/latest/test_kit/fn.poll_once.html) | advance a pinned future exactly one poll; returns `Some(output)` if ready |
| [`assert_ready`](https://docs.rs/test-kit/latest/test_kit/fn.assert_ready.html) | assert a future is ready; returns its output |
| [`assert_pending`](https://docs.rs/test-kit/latest/test_kit/fn.assert_pending.html) | assert a future is pending after one poll |
| [`noop_waker`](https://docs.rs/test-kit/latest/test_kit/fn.noop_waker.html) | a `&'static Waker` that records nothing |
| [`noop_context`](https://docs.rs/test-kit/latest/test_kit/fn.noop_context.html) | a `Context<'static>` built from the noop waker |
| [`future_size_bytes`](https://docs.rs/test-kit/latest/test_kit/fn.future_size_bytes.html) | in-place size of a future in bytes (the AS-2 budget check) |
| [`count_polls`](https://docs.rs/test-kit/latest/test_kit/fn.count_polls.html) | polls to `Ready` under the noop context (spawn-cost proxy) |
| [`assert_future_size_at_most!`](https://docs.rs/test-kit/latest/test_kit/macro.assert_future_size_at_most.html) | assert a future fits a byte budget, naming actual vs budget |

## How do I measure task size?

ASYNC-STANDARD (AS-1..AS-10) budgets a future by task class. Measure with `future_size_bytes(&fut)`, record the budget in REQUIREMENTS.md (AS-1), and assert it (AS-2):

```rust
use test_kit::assert_future_size_at_most;

let fut = handle_request(&req);
assert_future_size_at_most!(fut, 256); // T3 hot path
```

`count_polls(fut, budget)` returns how many polls a future takes to resolve under the noop waker: fewer polls means less executor work per spawn. A future that parks on a real wake exhausts the budget and panics.

## What is the determinism contract?

Polling uses a noop waker and a bounded yield loop: no timer, no randomness, no executor scheduling. A test that passes once passes every time, on every runtime, because the runtime is not involved.

## Which futures suit which helper?

- Immediate-value futures: `busy_block_on` or `assert_ready`.
- Poll-state assertions (does this stream return `Pending` before its first wake?): `poll_once` + `assert_pending`.
- Waker-behavior tests (does this future wake correctly?): `noop_context` with your own counting waker alongside.
