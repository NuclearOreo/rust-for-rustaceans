//! # Versioning
//!
//! > All Rust crates are versioned and are expected to follow Cargo’s
//! > implementation of semantic versioning. _Semantic versioning_ dictates the
//! > rules for what kinds of changes require what kinds of version increases and
//! > for which versions are considered compatible, and in what ways. The RFC 1105
//! > standard itself is well worth reading (it’s not horribly technical), but to
//! > summarize, it differentiates between three kinds of changes: breaking
//! > changes, which require a major version change; additions, which require a
//! > minor version change; and bug fixes, which require only a patch version
//! > change. RFC 1105 does a decent job of outlining what constitutes a breaking
//! > change in Rust, and we’ve touched on some aspects of it elsewhere in this
//! > book.
//!
//! > I won’t go into detail here about the exact semantics of the different types
//! > of changes. Instead, I want to highlight some less straightforward ways
//! > version numbers come up in the Rust ecosystem, which you need to keep in mind
//! > when deciding how to version your own crates.
//!
//! The section's topics become the modules here:
//!
//! | Module | Book topic | What it pins down |
//! | --- | --- | --- |
//! | [`semver`] | Semantic versioning / RFC 1105 | breaking → major, addition → minor, bug fix → patch; a small [`Version`](semver::Version) model with `-alpha.N` ordering |
//! | [`minimum_versions`] | *Minimum Supported Rust Version*, *Minimal Dependency Versions* | an MSRV bump capped with `version = "2, <2.7"`; `hugs = "1.7.3"` vs `"1, <1.6"` having no overlap; `hugs = "1"` resolving minimally below what code needs; the `-Zminimal-versions` strategy |
//! | [`unreleased_versions`] | *Unreleased Versions* | after releasing, start the next patch with `-alpha.1`; additive/breaking changes move to the next `-alpha.1`; already-bumped numbers only bump alpha; releasing strips the suffix |
//!
//! # Changelogs
//!
//! > For all but the most trivial crates, I highly recommend keeping a
//! > changelog. There is little more frustrating than seeing that a dependency
//! > has received a major version bump and then having to dig through the Git
//! > logs to figure out what changed and how to update your code. I recommend
//! > that you do not just dump your Git logs into a file named _changelog_ , but
//! > instead keep a manual changelog. It is much more likely to be useful.
//!
//! > A simple but good format for changelogs is the Keep a Changelog format
//! > documented at <https://keepachangelog.com/> .
//!
//! The shape the book recommends, with the unreleased version in its own
//! section and changes grouped by kind:
//!
//! ```text
//! # Changelog
//!
//! ## [Unreleased]
//!
//! ## [2.1.0-alpha.1] - 2026-12-22
//! ### Added
//! - ...
//! ### Changed
//! - ...
//! ### Fixed
//! - ...
//! ```
//!
//! The versioning models here live in their own files; the repository itself
//! keeps its single `Cargo.toml` at `0.1.0` because chapters 1–7 add no
//! dependencies and no published releases are made.

pub mod minimum_versions;
pub mod semver;
pub mod unreleased_versions;
