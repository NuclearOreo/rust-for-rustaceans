//! # Performance Testing
//!
//! > Writing performance tests is difficult because it is often hard to
//! > accurately model a workload that reflects real-world usage of your crate.
//! > But having such tests is important; if your code suddenly runs 100 times
//! > slower, that really should be considered a bug, yet without a performance
//! > test you may not spot the regression.
//!
//! > Unlike with functional testing, performance tests do not have a common,
//! > well-defined output. ... Three particularly common pitfalls that are often
//! > overlooked are performance variance, compiler optimizations, and I/O
//! > overhead.
//!
//! ## Performance Variance
//!
//! > Performance can vary for a huge variety of reasons ... Ultimately, it is
//! > highly unlikely that if you run a benchmark twice, you’ll get the same
//! > result. ... In practice, our best friend in combating variance is to run
//! > each benchmark many times and then look at the _distribution_ of
//! > measurements rather than just a single one. ... crates like
//! > `hdrhistogram` enable us to look at statistics like “What range of runtime
//! > covers 95% of the samples we observed?” ... The `criterion` crate, for
//! > instance, does all of this and more for you.
//!
//! ## Compiler Optimizations
//!
//! > Compilers these days are really clever. They eliminate dead code, compute
//! > complex expressions at compile time, unroll loops, and perform other dark
//! > magic ... Normally this is great, but when we’re trying to measure how
//! > fast a particular piece of code is, the compiler’s smartness can give us
//! > invalid results.
//!
//! Listing 6-9: a suspiciously fast performance benchmark
//!
//! ```text
//! let mut vs = Vec::with_capacity(4);
//! let start = std::time::Instant::now();
//! for i in 0..4 {
//!   vs.push(i);
//! }
//! println!("took {:?}", start.elapsed());
//! ```
//!
//! > To avoid these kinds of optimizations for benchmarking, the standard
//! > library provides `std::hint::black_box` . ... At its core, it’s simply an
//! > identity function (one that takes `x` and returns `x` ) that tells the
//! > compiler to assume that the argument to the function is used in arbitrary
//! > (legal) ways.
//!
//! Listing 6-10: the corrected benchmark
//!
//! > We’ve told the compiler to assume that `vs` is used in arbitrary ways on
//! > each iteration of the loop ... Note that we used `vs.as_ptr()` and not,
//! > say, `&vs` . ... It is not legal to mutate the `Vec` through a shared
//! > reference, so if we used `black_box(&vs)` , the compiler might notice that
//! > `vs` will not change between iterations of the loop ...
//!
//! ## I/O Overhead Measurement
//!
//! > When writing benchmarks, it’s easy to accidentally measure the wrong
//! > thing. ... Listing 6-11 ... `println!` in the body of the loop does a lot
//! > of work behind the scenes ... And the time it takes to call
//! > `my_function` might pale in comparison.
//!
//! Listing 6-11: what are we really benchmarking here?
//!
//! ```text
//! let start = std::time::Instant::now();
//! for i in 0..1_000_000 {
//!   println!("iteration {}", i);
//!   my_function();
//! }
//! println!("took {:?}", start.elapsed());
//! ```
//!
//! > Luckily, this particular issue is often easy to work around once you are
//! > aware of it. Make sure that the body of your benchmarking loop contains
//! > almost nothing but the particular code you want to measure. All other code
//! > should run either before the benchmark begins or outside of the measured
//! > part of the benchmark.

use std::hint::black_box;
use std::time::{Duration, Instant};

/// The percentile (0–100) from a sample distribution, the statistic
/// `hdrhistogram` provides and a single `Instant::elapsed()` cannot.
pub fn percentile(samples: &mut [u64], p: u8) -> u64 {
    assert!(
        !samples.is_empty(),
        "a percentile needs at least one sample"
    );
    assert!(p <= 100, "percentile must be between 0 and 100");
    samples.sort_unstable();
    let rank = (usize::from(p) * samples.len()).div_ceil(100);
    samples[rank.saturating_sub(1)]
}

/// Listing 6-10: each `push` is bracketed by `black_box(vs.as_ptr())`, so the
/// compiler can no longer treat the loop as dead code.
///
/// The timing is returned for illustration; the test asserts only the vector
/// contents so the suite does not depend on machine speed.
pub fn listing_6_10_with_black_box() -> (Vec<usize>, Duration) {
    let mut vs = Vec::with_capacity(4);
    let start = Instant::now();
    for i in 0..4 {
        black_box(vs.as_ptr());
        vs.push(i);
        black_box(vs.as_ptr());
    }
    (vs, start.elapsed())
}

/// `black_box` is the identity: it returns its argument unchanged, while
/// encouraging the compiler to compute it and keep it observable.
pub fn black_box_is_the_identity() {
    assert_eq!(black_box(42), 42);
}

/// The function whose real work Listing 6-11 buries under I/O.
pub fn my_function(x: u32) -> u32 {
    x.wrapping_mul(2).wrapping_add(1)
}

/// The corrected measurement: input generation and reporting happen outside
/// the timed region, and only `my_function` calls are inside it.
pub fn measure_only_my_function(count: u32) -> (u64, Duration) {
    let inputs: Vec<u32> = (0..count).collect();

    let start = Instant::now();
    let mut checksum = 0u64;
    for &input in &inputs {
        checksum = checksum.wrapping_add(u64::from(black_box(my_function(input))));
    }
    let elapsed = start.elapsed();

    // Formatting happens after the clock has stopped.
    let _report = format!("measured {count} calls in {elapsed:?}");
    (checksum, elapsed)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn percentile_reports_the_sample_distribution() {
        let mut samples = [30u64, 10, 20, 40, 50];
        assert_eq!(percentile(&mut samples, 50), 30);
        assert_eq!(percentile(&mut samples, 95), 50);
        assert_eq!(percentile(&mut samples, 100), 50);
        // The distribution shows the tail a single run might miss.
        let mut with_outlier = [10u64, 10, 10, 10, 900];
        assert_eq!(percentile(&mut with_outlier, 50), 10);
        assert_eq!(percentile(&mut with_outlier, 100), 900);
    }

    #[test]
    fn listing_6_10_with_black_box_keeps_the_pushes() {
        let (vs, _elapsed) = listing_6_10_with_black_box();
        assert_eq!(vs, vec![0, 1, 2, 3]);
    }

    #[test]
    fn black_box_is_the_identity_runs() {
        black_box_is_the_identity();
    }

    #[test]
    fn measure_only_my_function_excludes_formatting_from_the_timed_loop() {
        // 0..4 => 1, 3, 5, 7 => checksum 16.
        let (checksum, _elapsed) = measure_only_my_function(4);
        assert_eq!(checksum, 16);
    }
}
