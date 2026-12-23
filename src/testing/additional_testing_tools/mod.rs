//! # Additional Testing Tools
//!
//! > There’s a lot more to testing than just running test functions and seeing
//! > that they produce the expected result. A thorough survey of testing
//! > techniques, methodologies, and tools is outside the scope of this book,
//! > but there are some key Rust-specific pieces that you should know about as
//! > you expand your testing repertoire.
//!
//! The section's four `#####` subsections become the modules here:
//!
//! | Module | Book subsection | What it pins down |
//! | --- | --- | --- |
//! | [`linting`] | *Linting* | clippy correctness lints on the book's `a = b; b = a` and `y.next()` examples, `#[allow(clippy::...)]`, and the compiler's optional lints |
//! | [`test_generation`] | *Test Generation* | fuzzing (Listing 6-7), `Arbitrary`-style byte decoding, property-based testing against an oracle, and operation-sequence shrinking |
//! | [`test_augmentation`] | *Test Augmentation* | Listing 6-8 compile-only, what Miri detects, and a Loom-style enumerator over thread schedules |
//! | [`performance_testing`] | *Performance Testing* | Listings 6-9/6-10 `black_box`, performance variance as a distribution, and Listing 6-11's I/O overhead |
//!
//! The tools the book recommends for these — `clippy`, `cargo-fuzz`, `arbitrary`,
//! `proptest`, `miri`, `loom`, `criterion`, `hdrhistogram` — are not dependencies
//! of this crate: chapters 1–7 stay dependency-free. The Rust-side mechanisms
//! are modeled or exercised with the standard library; listings that need an
//! external crate stay `text` blocks. Clippy itself is run through the
//! verification loop:
//!
//! ```sh
//! cargo clippy --all-targets
//! cargo test
//! ```

pub mod linting;
pub mod performance_testing;
pub mod test_augmentation;
pub mod test_generation;
