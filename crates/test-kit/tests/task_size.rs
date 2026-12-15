//! Measured task sizes for the future shapes estate code actually
//! builds (ASYNC-STANDARD AS-2 evidence). The numbers print; run
//! `cargo test --test task_size -- --nocapture` to read them.

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::future::{poll_fn, Future};
use core::pin::pin;
use core::task::Poll;
use test_kit::{count_polls, future_size_bytes};

/// The handler shape: an async fn whose parameters live in the future
/// across an await point.
async fn handler(buf: [u8; 64], n: u64) -> u64 {
    let n = core::future::ready(n).await;
    buf.iter().map(|&b| u64::from(b)).sum::<u64>() + n
}

/// First-ready-wins over two pinned futures: the `select!` shape,
/// without a runtime and without unsafe pin projection.
async fn select_first<A, B>(a: A, b: B) -> A::Output
where
    A: Future,
    B: Future<Output = A::Output>,
{
    let mut a = pin!(a);
    let mut b = pin!(b);
    poll_fn(move |cx| {
        if let Poll::Ready(v) = a.as_mut().poll(cx) {
            return Poll::Ready(v);
        }
        if let Poll::Ready(v) = b.as_mut().poll(cx) {
            return Poll::Ready(v);
        }
        Poll::Pending
    })
    .await
}

/// Print (and sanity-check) the in-place size and poll count of common
/// future shapes: the AS-2 measurement evidence.
#[test]
fn measured_task_costs() {
    let immediate = async { 1u8 };
    let with_state = handler([0u8; 64], 7);
    let boxed = Box::pin(handler([0u8; 64], 7));
    let join = async {
        let a = async { 1u8 };
        let b = async { 2u16 };
        (a.await, b.await)
    };
    let select = select_first(async { 1u8 }, async { 2u8 });

    let sizes = [
        ("async { 1u8 }", future_size_bytes(&immediate)),
        ("async fn([u8; 64], u64)", future_size_bytes(&with_state)),
        ("Box::pin(async fn)", future_size_bytes(&boxed)),
        ("join(two async blocks)", future_size_bytes(&join)),
        ("select(first-ready)", future_size_bytes(&select)),
    ];
    println!("{:<24} {:>6}", "shape", "bytes");
    for (shape, size) in sizes {
        println!("{shape:<24} {size:>6}");
    }

    // A box trades inline state for one pointer: the AS-3 shape.
    assert!(
        future_size_bytes(&boxed) < future_size_bytes(&with_state),
        "boxing should shrink the future below its inline state"
    );

    let mut first = true;
    let yielding = poll_fn(move |_| {
        if first {
            first = false;
            Poll::Pending
        } else {
            Poll::Ready(2u8)
        }
    });
    let join = async {
        let a = async { 1u8 };
        let b = async { 2u16 };
        (a.await, b.await)
    };

    let counts = [
        ("async { 1u8 }", count_polls(immediate, 8)),
        ("one pending poll", count_polls(yielding, 8)),
        ("join(two ready blocks)", count_polls(join, 8)),
    ];
    println!("{:<24} {:>6}", "shape", "polls");
    for (shape, polls) in counts {
        println!("{shape:<24} {polls:>6}");
    }
    assert_eq!(counts[0].1, 1, "an immediate future resolves in one poll");
    assert_eq!(counts[1].1, 2, "one pending poll costs exactly one more");
}
