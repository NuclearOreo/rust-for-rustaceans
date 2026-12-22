//! # Project Configuration
//!
//! > Running `cargo new` sets you up with a minimal _Cargo.toml_ that has the
//! > crate’s name, its version number, some author information, and an empty list
//! > of dependencies. That will take you pretty far, but as your project matures,
//! > there are a number of useful things you may want to add to your _Cargo.toml_.
//!
//! The section covers package metadata and two pieces of build configuration:
//!
//! | Module | Book subsection | What it pins down |
//! | --- | --- | --- |
//! | [`crate_metadata`] | *Crate Metadata* | `description`, `readme`, `default-run`, `keywords`, `categories`, `include`/`exclude`, `publish`; this crate's own manifest carries real metadata, readable through Cargo's `CARGO_PKG_*` compile-time environment variables |
//! | [`patches`] | *Build Configuration* → `[patch]`, Listings 5-6 and 5-7 | temporarily overriding a dependency's source; distinct patch identifiers plus `package = "..."` target different major versions; patches are local to the dependent's own manifest |
//! | [`profiles`] | *Build Configuration* → `[profile]`, `[profile.*.panic]`, *Profile Overrides*, Listing 5-8 | `opt-level`/`codegen-units`/`lto`, debugging flags and `panic`; observing `debug_assertions` and `overflow-checks` across dev and release, and the `[profile.<name>.package.<crate>]` override |
//!
//! # Crates vs. packages
//!
//! > You may wonder what the difference between a package and a crate is. These
//! > two terms are often used interchangeably in informal contexts, but they also
//! > have specific definitions that vary depending on whether you’re talking about
//! > the Rust compiler, Cargo, _crates.io_ , or something else. I personally think
//! > of a crate as a Rust module hierarchy starting at a root _.rs_ file ... In
//! > contrast, a package is a collection of crates and metadata, so essentially
//! > all that’s described by a _Cargo.toml_ file. That may include a library
//! > crate, multiple binary crates, some integration test crates, and maybe even
//! > multiple workspace members that themselves have _Cargo.toml_ files.
//!
//! This study repo is one package (`Cargo.toml`) containing one library crate
//! (`src/lib.rs`) whose doctests compile as small separate crates. The metadata
//! added to its `[package]` section is real and assertable from the crate
//! through `CARGO_PKG_*` variables; patch and profile tables stay manifest text
//! plus Rust-side models/observations, since chapters 1–7 add no dependencies.

pub mod crate_metadata;
pub mod patches;
pub mod profiles;
