//! Deterministic counter benchmarks (ADR-0022): the probe overhead
//! itself (`busy_block_on` over an immediately-ready future).
#![allow(missing_docs)]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use iai_callgrind::{black_box, library_benchmark, library_benchmark_group, main};
use test_kit::busy_block_on;

#[library_benchmark]
fn bench_busy_block_on_immediate() -> u64 {
    busy_block_on(async { black_box(7u64) })
}

library_benchmark_group!(
    name = bench_test_kit;
    benchmarks = bench_busy_block_on_immediate
);
main!(library_benchmark_groups = bench_test_kit);
