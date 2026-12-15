# test-kit documentation

 test-kit is a testing-rigor kit for async Rust: deterministic executor probes and poll assertion helpers — the patterns estate async tests kept copy-pasting, as one shared dev-dependency leaf.

## What it solves

Testing futures without an executor runtime is awkward: `tokio::test` pulls the whole runtime into every test crate, and hand-rolled `noop` wakers get copy-pasted with subtle bugs. test-kit provides the deterministic tools once — runtime-portable, std-only, with assertion helpers that fail loudly.

## The helper surface

[`busy_block_on`] drives a future to completion on the current thread; [`poll_once`] advances a future exactly one poll; [`assert_ready`] and [`assert_pending`] state expected poll outcomes; [`noop_waker`] and [`noop_context`] build the raw polling machinery. [`future_size_bytes`], [`count_polls`], and [`assert_future_size_at_most!`] carry the ASYNC-STANDARD task-size recipe.

## Where to start

- [Quickstart](/docs/quickstart.html): add it as a dev-dependency and write your first executor-free test.
- [API](/docs/api.html): every function, with the determinism contract.
- [FAQ](/docs/faq.html): why it is a dev-dependency by design, and how it stays runtime-portable.

[`busy_block_on`]: https://docs.rs/test-kit/latest/test_kit/fn.busy_block_on.html
