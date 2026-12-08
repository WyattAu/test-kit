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

## What is the determinism contract?

Polling uses a noop waker and a bounded yield loop: no timer, no randomness, no executor scheduling. A test that passes once passes every time, on every runtime, because the runtime is not involved.

## Which futures suit which helper?

- Immediate-value futures: `busy_block_on` or `assert_ready`.
- Poll-state assertions (does this stream return `Pending` before its first wake?): `poll_once` + `assert_pending`.
- Waker-behavior tests (does this future wake correctly?): `noop_context` with your own counting waker alongside.
