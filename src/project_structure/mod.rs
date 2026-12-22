//! Chapter 5 — *Project Structure*.
//!
//! > This chapter provides some ideas for structuring your Rust projects. For
//! > simple projects, the structure set up by `cargo new` is likely to be
//! > something you think little about. ... However, as a project grows in size
//! > and complexity, you'll find that you need to go beyond that. Maybe the
//! > compilation time for your crate is getting out of hand, or you need
//! > conditional dependencies, or you need a better strategy for continuous
//! > integration. In this chapter, we will look at some of the tools that the
//! > Rust language, and Cargo in particular, provide that make it easier to
//! > manage such things.
//!
//! The chapter's sections:
//!
//! | Section | Directory | Status |
//! | --- | --- | --- |
//! | *Features* | [`features`] | covered: feature lists, default features, optional dependencies, `#[cfg]` and `cfg!` |
//! | *Workspaces* | — | not started |
//! | *Project Configuration* | — | not started |
//! | *Conditional Compilation* | — | not started |
//! | *Versioning* | — | not started |
//!
//! # Features are the one section with manifest state
//!
//! The Features section is about how Cargo resolves build flags and how code
//! reacts to them, so the study crate carries two real, empty features in its
//! own `Cargo.toml`:
//!
//! ```toml
//! [features]
//! default = ["extra-component"]
//! extra-component = []
//! extra-behavior = ["extra-component"]
//! ```
//!
//! `extra-component` is a default feature (the shape of Listing 5-3's
//! `default = ["derive"]`), and `extra-behavior` lists `extra-component` (the
//! shape of Listing 5-1's `derive = ["syn"]`). They add no dependencies, so the
//! optional-dependency listings stay manifest snippets in
//! [`features::defining_and_including`], but the feature-gating and default
//! mechanics are exercised by the compiler for real.

pub mod features;
