# Frequently asked questions

## Why a dev-dependency by design?

test-kit exists for test code; shipping it as a regular dependency would put test plumbing into production builds. The estate marks it dev-dependency-only in every consumer, which keeps production `Cargo.lock`s clean.

## Does it depend on tokio?

No. The kit is runtime-portable by construction: a noop waker, a bounded yield loop, and std only. Tests written against test-kit run under any executor — or with none.

## How is it deterministic?

No timers and no scheduling: futures are polled on the current thread with a noop waker, and the yield loop is bounded. The same future produces the same poll sequence every run.

## Is there unsafe code?

The crate is estate-gated with clippy pedantic and deny-unsafe posture; the assertion helpers use plain `Pin`/`Context` plumbing only.

## Who uses it?

Estate async tests consume it as a shared dev-dependency leaf (roadmap R-1); the estate-integration suite exercises it on every change.
