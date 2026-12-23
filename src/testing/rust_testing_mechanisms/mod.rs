//! # Rust Testing Mechanisms
//!
//! > To understand the various testing mechanisms Rust provides, you must
//! > first understand how Rust builds and runs tests. When you run
//! > `cargo test --lib`, the only special thing Cargo does is pass the `--test`
//! > flag to `rustc`. This flag tells `rustc` to produce a test binary that
//! > runs all the unit tests, rather than just compiling the crate’s library or
//! > binary. Behind the scenes, `--test` has two primary effects. First, it
//! > enables `cfg(test)` so that you can conditionally include testing code
//! > (more on that in a bit). Second, it makes the compiler generate a _test
//! > harness_: a carefully generated `main` function that invokes each
//! > `#[test]` function in your program when it’s run.
//!
//! The section's three `#####` subsections become the modules here:
//!
//! | Module | Book subsection | What it pins down |
//! | --- | --- | --- |
//! | [`test_harness`] | *The Test Harness* | `#[test]` descriptors, `#[should_panic]`, `#[ignore]`, the default harness's flags, and Listing 6-1's `harness = false` opt-out |
//! | [`cfg_test`] | *`#[cfg(test)]`* | mocking through generics, test-only APIs (Listings 6-2 and 6-3), test-only bookkeeping (Listing 6-4), and `test` set only for the crate being tested |
//! | [`doctests`] | *Doctests* | auto-wrapped `main`, hidden `#` lines (Listing 6-5), `?` return types, `should_panic`/`ignore`/`no_run`, and `compile_fail` (Listing 6-6) |
//!
//! # What is real in this section
//!
//! Unlike Chapter 5's manifest snippets, the integration-test claims run for
//! real. The package has a `tests/` directory:
//!
//! * `tests/integration_harness.rs` is an ordinary integration test, compiled
//!   as its own crate against the library compiled *without* `cfg(test)`.
//! * `tests/harnessless.rs` is Listing 6-1's `harness = false` test: it has no
//!   generated `main` and no `#[test]` magic, just a plain `fn main` that runs
//!   the assertions and reports the result.
//!
//! Verify those, plus the section's doctests, with:
//!
//! ```sh
//! cargo test
//! cargo test --test integration_harness
//! cargo test --test harnessless
//! ```

pub mod cfg_test;
pub mod doctests;
pub mod test_harness;
