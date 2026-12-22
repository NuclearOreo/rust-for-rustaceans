//! # Features
//!
//! > _Features_ are Rust's primary tool for customizing projects. At its core,
//! > a feature is just a build flag that crates can pass to their dependencies in
//! > order to add optional functionality. Features carry no semantic meaning in
//! > and of themselves—instead, _you_ choose what a feature means for _your_
//! > crate.
//!
//! > Generally, we use features in three ways: to enable optional dependencies,
//! > to conditionally include additional components of a crate, and to augment
//! > the behavior of the code. Note that all of these uses are _additive_;
//! > features can add to the functionality of the crate, but they shouldn't
//! > generally do things like remove modules or replace types or function
//! > signatures. This stems from the principle that if a developer makes a
//! > simple change to their _Cargo.toml_, such as adding a new dependency or
//! > enabling a feature, that shouldn't make their crate stop compiling.
//!
//! > For that reason, we generally follow the principle that if crate A compiles
//! > against crate C with some set of features, it should also compile if all
//! > features are enabled on crate C.
//!
//! > Cargo leans into this principle quite hard. For example, if two crates (A
//! > and B) both depend on crate C, but they each enable different features on
//! > C, Cargo will compile crate C only once, with _all_ the features that
//! > either A or B requires. That is, it'll take the union of the requested
//! > features for C across A and B. Because of this, it's generally hard to add
//! > mutually exclusive features to Rust crates; chances are that some two
//! > dependents will depend on the crate with different features, and if those
//! > features are mutually exclusive, the downstream crate will fail to build.
//!
//! The section's two subsections become the modules here:
//!
//! | Module | Book subsection | What it pins down |
//! | --- | --- | --- |
//! | [`defining_and_including`] | *Defining and Including Features*, Listings 5-1–5-3, *Optional Dependencies as Features* | features live in `Cargo.toml`; a feature's list enables other features; default features and opting out; optional dependencies are implicit features and can be renamed; Cargo unions feature requests |
//! | [`using_features`] | *Using Features in Your Crate* | `#[cfg(feature = "...")]` on items, fields, arguments, and statements; `cfg!` as a compile-time `bool`; feature-gated public API must stay additive (`#[non_exhaustive]`); `#[cfg]` cannot go on arbitrary expressions (`E0658`) |
//!
//! # The features this crate really has
//!
//! `Cargo.toml` defines two empty features for this section:
//!
//! ```toml
//! [features]
//! default = ["extra-component"]
//! extra-component = []
//! extra-behavior = ["extra-component"]
//! ```
//!
//! They add no dependency (chapters 1–7 keep the crate dependency-free), so
//! the optional-dependency listings in [`defining_and_including`] are manifest
//! text rather than compiled crates. Everything that is Rust-side is real:
//! `extra-component` is on by default, `extra-behavior` is opt-in and enables
//! `extra-component` through its feature list, and the demos compile in every
//! combination:
//!
//! ```sh
//! cargo test
//! cargo test --no-default-features
//! cargo test --all-features
//! ```
//!
//! > **NOTE** _I highly recommend that you configure your continuous
//! > integration infrastructure to check that your crate compiles for any
//! > combination of its features. One tool that helps you do this is
//! > `cargo-hack` ..._

pub mod defining_and_including;
pub mod using_features;
