//! Executor probes and poll assertion helpers for async tests.
//!
//! The estate's testing-rigor kit (roadmap R-1): the async-test
//! patterns estate crates kept copy-pasting — a deterministic
//! `busy_block_on` probe (noop waker + yield loop), noop contexts, and
//! poll assertions that distinguish `Ready` from `Pending` with the
//! right failure messages.
//!
//! Panics are the failure signal: this kit is a dev-dependency
//! consumed by test code, where a panic IS the assertion. Determinism
//! contract: the probes never wake from real timers; progress comes
//! only from yields and peer threads, so tests are replayable.
//!
//! std posture: the probes use `std::thread::yield_now` and real
//! mutexes are unnecessary (the noop waker is inert); a
//! cross-thread parking probe lives in `tests/` if a consumer needs
//! the pattern.

use core::future::Future;
use core::pin::pin;
use core::pin::Pin;
use core::task::{Context, Poll, Waker};

/// A no-op waker shared by every probe: waking is a no-op, so parked
/// futures only progress through the yield loop (or a peer thread).
#[must_use]
pub fn noop_waker() -> &'static Waker {
    Waker::noop()
}

/// A context over the no-op waker (`Waker::noop` is backed by a
/// `'static` instance, so the context borrows nothing).
#[must_use]
pub fn noop_context() -> Context<'static> {
    Context::from_waker(Waker::noop())
}

/// Drive a future to completion on this thread: a no-op waker plus a
/// yield loop. Deterministic (no timers, no executor); progress comes
/// from yields and peer threads. A future that parks on something no
/// peer will ever satisfy spins forever by design — that shape needs
/// real threads or loom, not this probe.
pub fn busy_block_on<F: Future>(fut: F) -> F::Output {
    // pinned internally: async blocks are !Unpin, and the probe owns
    // the future for its whole lifetime
    let waker = Waker::noop();
    let mut cx = Context::from_waker(waker);
    let mut fut = pin!(fut);
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

/// Poll a future once with the no-op context. `Some(output)` when the
/// future resolved on this poll; `None` when it is still pending.
#[must_use]
pub fn poll_once<F: Future>(fut: Pin<&mut F>) -> Option<F::Output> {
    let waker = Waker::noop();
    let mut cx = Context::from_waker(waker);
    fut.poll(&mut cx).ready()
}

/// Assert a one-shot poll is `Ready` and return the output.
///
/// # Panics
/// Panics with the future's pending state when the poll is `Pending`
/// (that is this kit's failure signal).
#[must_use]
pub fn assert_ready<F: Future>(fut: Pin<&mut F>) -> F::Output
where
    F::Output: core::fmt::Debug,
{
    let waker = Waker::noop();
    let mut cx = Context::from_waker(waker);
    match fut.poll(&mut cx) {
        Poll::Ready(v) => v,
        Poll::Pending => panic!("expected Ready, got Pending"),
    }
}

/// Assert a one-shot poll is `Pending` (the future parked).
///
/// # Panics
/// Panics with the resolved output when the poll is `Ready` (that is
/// this kit's failure signal).
pub fn assert_pending<F: Future>(fut: Pin<&mut F>)
where
    F::Output: core::fmt::Debug,
{
    let waker = Waker::noop();
    let mut cx = Context::from_waker(waker);
    if let Poll::Ready(v) = fut.poll(&mut cx) {
        panic!("expected Pending, got Ready({v:?})");
    }
}

/// Private helper: `Poll::ready` equivalent (that associated fn is
/// nightly-only), used by the probe helpers.
trait PollReadyExt<Out> {
    /// `Some(output)` when `Ready`; `None` when `Pending`.
    fn ready(self) -> Option<Out>;
}

impl<Out> PollReadyExt<Out> for Poll<Out> {
    fn ready(self) -> Option<Out> {
        match self {
            Poll::Ready(v) => Some(v),
            Poll::Pending => None,
        }
    }
}

#[cfg(test)]
// Probe self-tests: panics are the assertion signal.
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{assert_pending, assert_ready, busy_block_on, noop_context, noop_waker, poll_once};

    /// Every probe surface resolves an immediately-ready future.
    #[test]
    fn ready_paths_resolve() {
        let fut = pin!(async { 5u64 });
        assert_eq!(poll_once(fut), Some(5));
        let fut = pin!(async { "x" });
        assert_eq!(assert_ready(fut), "x");
        let mut cx = noop_context();
        let mut fut = pin!(async { true });
        assert!(fut.as_mut().poll(&mut cx).is_ready());
        let out = busy_block_on(async { 3u64 });
        assert_eq!(out, 3);
    }

    /// A never-ready future parks through every probe (the `Pending`
    /// arms of `assert_pending` and the helper's `None` mapping are both
    /// exercised).
    #[test]
    fn never_ready_parks_through_every_probe() {
        struct Never;
        impl Future for Never {
            type Output = u8;
            fn poll(self: core::pin::Pin<&mut Self>, _: &mut Context<'_>) -> Poll<u8> {
                Poll::Pending
            }
        }
        let fut = pin!(Never);
        assert_pending(fut);
        let fut = pin!(Never);
        assert_eq!(poll_once(fut), None);
        // the builder surface: noop_waker feeds noop_context, both of
        // which drive the probes above
        let waker = noop_waker();
        let mut cx = noop_context();
        let mut ready = pin!(async { 1u64 });
        assert!(matches!(ready.as_mut().poll(&mut cx), Poll::Ready(1)));
        let _ = waker;
    }

    use core::future::Future;
    use core::pin::pin;
    use core::task::{Context, Poll};
}
