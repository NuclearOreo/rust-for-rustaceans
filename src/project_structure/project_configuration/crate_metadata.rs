//! # Project Configuration — Crate Metadata
//!
//! > The first and most obvious thing to add to your _Cargo.toml_ is all the
//! > metadata directives that Cargo supports. In addition to obvious fields like
//! > `description` and `homepage` , it can be useful to include information such
//! > as the path to a _README_ for the crate ( `readme` ), the default binary to
//! > run with `cargo run` ( `default-run` ), and additional `keywords` and
//! > `categories` to help _crates.io_ categorize your crate.
//!
//! > For crates with a more convoluted project layout, it’s also useful to set the
//! > `include` and `exclude` metadata fields. These dictate which files should be
//! > included and published in your package. By default, Cargo includes all files
//! > in a crate’s directory except any listed in your _.gitignore_ file, but this
//! > may not be what you want if you also have large test fixtures, unrelated
//! > scripts, or other auxiliary data in the same directory that you _do_ want
//! > under version control. As their names suggest, `include` and `exclude` allow
//! > you to include only a specific set of files or exclude files matching a
//! > given set of patterns, respectively.
//!
//! > **NOTE** _If you have a crate that should never be published, or should be
//! > published only to certain alternative registries (that is, not to_
//! > crates.io _), you can set the_ _`publish` directive to_ _`false` or to a list
//! > of allowed registries._
//!
//! > The list of metadata directives you can use continues to grow, so make sure
//! > to periodically check in on the Manifest Format page of the Cargo reference
//! > ...
//!
//! This study crate carries the metadata it is describing in its own
//! `[package]` section:
//!
//! ```toml
//! [package]
//! name = "rust-for-rustaceans"
//! version = "0.1.0"
//! edition = "2024"
//! description = "A hands-on study workspace for Rust for Rustaceans"
//! readme = "README.md"
//! publish = false
//! keywords = ["rust", "book", "study"]
//! categories = ["education"]
//! exclude = ["book/"]
//! ```
//!
//! `publish = false` marks this as a crate that should never be published;
//! `exclude = ["book/"]` keeps the local copyrighted book copy out of any
//! package. For contrast, an `include` list is the allow-list alternative:
//!
//! ```toml
//! [package]
//! include = ["src/**/*.rs", "Cargo.toml", "README.md"]
//! ```
//!
//! Cargo provides several package metadata fields to the compiled crate as
//! `CARGO_PKG_*` environment variables, so the metadata is testable without
//! parsing the manifest by hand.

/// > The first and most obvious thing to add to your _Cargo.toml_ is all the
/// > metadata directives that Cargo supports.
///
/// Cargo passes the package's name, version, description, and README path to
/// `rustc` as compile-time environment variables.
pub fn cargo_exposes_package_metadata_to_the_crate() {
    assert_eq!(env!("CARGO_PKG_NAME"), "rust-for-rustaceans");
    assert_eq!(env!("CARGO_PKG_VERSION"), "0.1.0");
    assert_eq!(env!("CARGO_PKG_VERSION_MAJOR"), "0");
    assert_eq!(env!("CARGO_PKG_VERSION_MINOR"), "1");
    assert_eq!(env!("CARGO_PKG_VERSION_PATCH"), "0");
    assert_eq!(
        env!("CARGO_PKG_DESCRIPTION"),
        "A hands-on study workspace for Rust for Rustaceans"
    );
    assert_eq!(env!("CARGO_PKG_README"), "README.md");
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn cargo_exposes_package_metadata_to_the_crate_runs() {
        cargo_exposes_package_metadata_to_the_crate();
    }
}
