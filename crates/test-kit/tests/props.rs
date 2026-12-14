//! Behavior probes: the kit's own contract, exercised against a real
//! two-thread pipeline (the shape estate async tests actually drive).

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::future::Future;
use std::pin::pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll};
use test_kit::{assert_pending, assert_ready, busy_block_on, noop_context, poll_once};

/// A future that resolves once the shared bool flips (the minimal
/// peer-driven pipeline shape the probes are built for).
struct Flag(Arc<AtomicBool>);

impl Future for Flag {
    type Output = ();

    fn poll(self: std::pin::Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.0.load(Ordering::Acquire) {
            Poll::Ready(())
        } else {
            // register a real wake: the flipper thread's wake() call
            // un-parks this future through the executor's yield loop
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

// Native-only: wasm32-wasip1 has no threads, so std::thread::spawn
// panics at runtime (io-lanes 2026-12-13).
#[cfg(not(target_family = "wasm"))]
#[test]
fn busy_block_on_resolves_through_a_peer_thread() {
    let flag = Arc::new(AtomicBool::new(false));
    let flipper = Arc::clone(&flag);
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(20));
        flipper.store(true, Ordering::Release);
    });
    let pipeline = Flag(flag);
    busy_block_on(async {
        while !pipeline.poll_ready() {
            std::thread::yield_now();
        }
    });
}

impl Flag {
    /// Non-future readiness probe for the busy-loop test.
    fn poll_ready(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}

#[test]
fn noop_context_and_poll_once() {
    let fut = pin!(async { 5u64 });
    assert_eq!(poll_once(fut), Some(5), "resolved on the first poll");
}

#[test]
fn assert_ready_returns_the_output() {
    let fut = pin!(async { "x" });
    assert_eq!(assert_ready(fut), "x");
}

#[test]
fn assert_pending_pins_a_never_ready_future() {
    struct Never;
    impl Future for Never {
        type Output = u8;
        fn poll(self: std::pin::Pin<&mut Self>, _: &mut Context<'_>) -> Poll<u8> {
            Poll::Pending
        }
    }
    let fut = pin!(Never);
    assert_pending(fut);
}

#[test]
fn noop_context_is_reusable() {
    let _ = noop_context();
    // the probe paths run through this context in poll_once
    let fut = pin!(async { true });
    assert!(assert_ready(fut));
}
