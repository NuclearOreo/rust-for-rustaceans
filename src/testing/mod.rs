//! Chapter 6 — *Testing*.
//!
//! > In this chapter, we’ll look at the various ways in which you can extend
//! > Rust’s testing capabilities and what other kinds of testing you may want
//! > to add into your testing mix. Rust comes with a number of builtin testing
//! > facilities that are well covered in _The Rust Programming Language_,
//! > represented primarily by the `#[test]` attribute and the _tests/_
//! > directory. ... However, as the codebase develops and your testing needs
//! > grow more elaborate, you may need to go beyond just tagging `#[test]` onto
//! > individual functions.
//!
//! > This chapter is divided into two main sections. The first part covers Rust
//! > testing mechanisms, like the standard testing harness and conditional
//! > testing code. The second looks at other ways to evaluate the correctness
//! > of your Rust code, such as benchmarking, linting, and fuzzing.
//!
//! The chapter's sections:
//!
//! | Section | Directory | Status |
//! | --- | --- | --- |
//! | *Rust Testing Mechanisms* | [`rust_testing_mechanisms`] | covered: the test harness, `#[cfg(test)]`, and doctests |
//! | *Additional Testing Tools* | [`additional_testing_tools`] | covered: linting, test generation, test augmentation, and performance testing |

pub mod additional_testing_tools;
pub mod rust_testing_mechanisms;
