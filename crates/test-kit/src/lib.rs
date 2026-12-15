//! Executor probes and poll assertion helpers for async tests.
//!
//! The estate's testing-rigor kit (roadmap R-1): the async-test
//! patterns estate crates kept copy-pasting — a deterministic
//! `busy_block_on` probe (noop waker + yield loop), noop contexts,
//! poll assertions that distinguish `Ready` from `Pending` with the
//! right failure messages, and the ASYNC-STANDARD task-size recipe
//! (`future_size_bytes`, `assert_future_size_at_most!`, `count_polls`).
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

/// In-place footprint of a future in bytes: the AS-2 budget check
/// (`size_of_val` over the unpolled future).
#[must_use]
pub fn future_size_bytes<F: Future + ?Sized>(fut: &F) -> usize {
    core::mem::size_of_val(fut)
}

/// Assert a future's in-place footprint fits a byte budget, naming the
/// actual size and the budget on failure. The future is bound once and
/// dropped unpolled (AS-2: build, measure, drop).
///
/// # Panics
/// Panics when `size_of_val(&future) > budget`.
#[macro_export]
macro_rules! assert_future_size_at_most {
    ($future:expr, $budget:expr $(,)?) => {{
        let budget: usize = $budget;
        let actual = $crate::future_size_bytes(&$future);
        assert!(
            actual <= budget,
            "future size {actual} B exceeds budget {budget} B",
        );
    }};
}

/// Spawn-cost proxy: poll a future with the no-op context until it
/// resolves and return how many polls that took (>= 1). Fewer polls to
/// `Ready` means less executor work behind one spawn.
///
/// # Panics
/// Panics when the future is still `Pending` after `budget` polls. The
/// noop waker never wakes anything, so a future that parks on a real
/// wake cannot progress and this is the failure signal for that shape.
#[must_use]
pub fn count_polls<F: Future>(fut: F, budget: usize) -> usize {
    let waker = Waker::noop();
    let mut cx = Context::from_waker(waker);
    let mut fut = pin!(fut);
    for polls in 1..=budget {
        if fut.as_mut().poll(&mut cx).is_ready() {
            return polls;
        }
    }
    panic!("future still Pending after {budget} polls");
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
    use super::{
        assert_pending, assert_ready, busy_block_on, count_polls, future_size_bytes, noop_context,
        noop_waker, poll_once,
    };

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

    /// The size helper reports the same footprint as `size_of_val`.
    #[test]
    fn future_size_matches_size_of_val() {
        let fut = async { 5u64 };
        assert_eq!(future_size_bytes(&fut), core::mem::size_of_val(&fut));
    }

    /// The size macro passes a future under budget.
    #[test]
    fn size_macro_passes_under_budget() {
        crate::assert_future_size_at_most!(async { 1u8 }, 64);
    }

    /// The size macro fires over budget with actual vs budget in the
    /// message (native-only: the fail case needs unwinding, absent on
    /// wasm).
    #[cfg(not(target_family = "wasm"))]
    #[test]
    #[should_panic(expected = "exceeds budget")]
    fn size_macro_fires_over_budget() {
        let buf = [0u8; 64];
        crate::assert_future_size_at_most!(async move { buf[0] }, 8);
    }

    /// An immediately-ready future costs one poll; one pending poll
    /// costs two.
    #[test]
    fn count_polls_counts_to_ready() {
        assert_eq!(count_polls(async { 1u8 }, 4), 1);
        let mut first = true;
        let yielding = core::future::poll_fn(move |_| {
            if first {
                first = false;
                Poll::Pending
            } else {
                Poll::Ready(2u8)
            }
        });
        assert_eq!(count_polls(yielding, 4), 2);
    }

    /// A parked future exhausts its poll budget (native-only: the fail
    /// case needs unwinding, absent on wasm).
    #[cfg(not(target_family = "wasm"))]
    #[test]
    #[should_panic(expected = "still Pending")]
    fn count_polls_fires_on_a_parked_future() {
        let _ = count_polls(core::future::pending::<()>(), 3);
    }

    use core::future::Future;
    use core::pin::pin;
    use core::task::{Context, Poll};
}
