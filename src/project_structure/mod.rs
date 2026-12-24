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
//! | *Workspaces* | [`workspaces`] | covered: Listing 5-4/5-5, shared `Cargo.lock`/target, `-p`/`--workspace`, recompilation graph, path-vs-version duplicate types |
//! | *Project Configuration* | [`project_configuration`] | covered: crate metadata via `CARGO_PKG_*`, `[patch]` major-version resolution, `[profile]` debug assertions/overflow checks, unwinding, profile overrides |
//! | *Conditional Compilation* | [`conditional_compilation`] | covered: `#[cfg]`/`#[cfg_attr]`/`cfg!`, all option categories, Listing 5-9 conditional dependencies, and custom `--cfg=ci` via `RUSTFLAGS` |
//! | *Versioning* | [`versioning`] | covered: RFC 1105 bump rules, MSRV and minimal dependency ranges, changelog format, unreleased `-alpha.N` workflow |
//!
//! # Manifest state across Chapter 5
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
//!
//! The Workspaces section stays at the model level: the study crate is a single
//! package and adds no subcrates, so Listing 5-4 and Listing 5-5 are TOML text,
//! while the recompilation graph and the duplicate-crate type mismatch are Rust
//! models in [`workspaces`].
//!
//! The Project Configuration section carries real `[package]` metadata in
//! `Cargo.toml` (assertable through `CARGO_PKG_*`); the `[patch]` and `[profile]`
//! listings stay TOML plus models/profile observations in
//! [`project_configuration`].
//!
//! Conditional Compilation declares the custom `cfg(ci)` option from
//! `build.rs` (`cargo::rustc-check-cfg=cfg(ci)`) and demonstrates it under both ordinary builds and
//! `RUSTFLAGS='--cfg=ci'`; the other platform/tool options are checked against
//! the compiler's actual target in [`conditional_compilation`].
//!
//! Versioning stays in Rust models too: `semver` supplies the shared version
//! type, `minimum_versions` models Cargo's range requirements and the
//! `-Zminimal-versions` strategy, and `unreleased_versions` implements the
//! book's `-alpha.N` between-releases workflow in [`versioning`].

pub mod conditional_compilation;
pub mod features;
pub mod project_configuration;
pub mod versioning;
pub mod workspaces;
