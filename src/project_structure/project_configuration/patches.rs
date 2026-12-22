//! # Project Configuration — `[patch]`
//!
//! > The `[patch]` section of _Cargo.toml_ allows you to specify a different
//! > source for a dependency that you can use temporarily, no matter where in
//! > your dependencies the patched dependency appears. This is invaluable when
//! > you need to compile your crate against a modified version of some transitive
//! > dependency to test a bug fix, a performance improvement, or a new minor
//! > release you’re about to publish. Listing 5-6 shows an example of how you
//! > might temporarily use a variant of a set of dependencies.
//!
//! Listing 5-6: overriding dependency sources in `Cargo.toml` using `[patch]`
//!
//! ```toml
//! [patch.crates-io]
//! # use a local (presumably modified) source
//! regex = { path = "/home/jon/regex" }
//! # use a modification on a git branch
//! serde = { git = "https://github.com/serde-rs/serde.git", branch = "faster" }
//! # patch a git dependency
//! [patch.'https://github.com/jonhoo/project.git']
//! project = { path = "/home/jon/project" }
//! ```
//!
//! > Even if you patch a dependency, Cargo takes care to check the crate versions
//! > so that you don’t accidentally end up patching the wrong major version of a
//! > crate. If you for some reason transitively depend on multiple major versions
//! > of the same crate, you can patch each one by giving them distinct
//! > identifiers, as shown in Listing 5-7.
//!
//! Listing 5-7: overriding multiple versions of the same crate using `[patch]`
//!
//! ```toml
//! [patch.crates-io]
//! nom4 = { path = "/home/jon/nom4", package = "nom" }
//! nom5 = { path = "/home/jon/nom5", package = "nom" }
//! ```
//!
//! > Cargo will look at the _Cargo.toml_ inside each path, realize that `/nom4`
//! > contains major version 4 and that `/nom5` contains major version 5, and
//! > patch the two versions appropriately. The `package` keyword tells Cargo to
//! > look for a crate by the name `nom` in both cases instead of using the
//! > dependency identifiers (the part on the left) as it does by default. You can
//! > use `package` this way in your regular dependencies as well to rename a
//! > dependency!
//!
//! > Keep in mind that patches are not taken into account in the package that’s
//! > uploaded when you publish a crate. A crate that depends on your crate will
//! > use only its own `[patch]` section (which may be empty), not that of your
//! > crate!
//!
//! [`PatchEntry`] and [`resolve_patch`] model the version check Cargo performs:
//! the left-hand identifiers (`nom4`, `nom5`) are not crate names; `package`
//! names the crate and the path's own `Cargo.toml` supplies the major version
//! that decides which patch applies.

/// One `[patch]` entry from Listing 5-7.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PatchEntry {
    /// The identifier on the left of `=` (`nom4`, `nom5`).
    pub identifier: &'static str,
    /// The real crate name from `package = "..."`.
    pub package: &'static str,
    /// The major version found in the patched path's own `Cargo.toml`.
    pub major: u32,
    /// The replacement source path.
    pub source: &'static str,
}

impl PatchEntry {
    /// Cargo only applies this patch to a dependency with the same package
    /// name and major version.
    pub fn matches(self, dependency: &str, major: u32) -> bool {
        self.package == dependency && self.major == major
    }
}

/// Listing 5-7's two patches, one per major version of `nom`.
pub const LISTING_5_7: [PatchEntry; 2] = [
    PatchEntry {
        identifier: "nom4",
        package: "nom",
        major: 4,
        source: "/home/jon/nom4",
    },
    PatchEntry {
        identifier: "nom5",
        package: "nom",
        major: 5,
        source: "/home/jon/nom5",
    },
];

/// Finds the patch Cargo would apply to `dependency` at `major`, if any.
pub fn resolve_patch(patches: &[PatchEntry], dependency: &str, major: u32) -> Option<PatchEntry> {
    patches
        .iter()
        .copied()
        .find(|patch| patch.matches(dependency, major))
}

// ---------------------------------------------------------------------------
// Demos
// ---------------------------------------------------------------------------

/// > Cargo will look at the _Cargo.toml_ inside each path, realize that `/nom4`
/// > contains major version 4 and that `/nom5` contains major version 5, and
/// > patch the two versions appropriately.
///
/// Distinct identifiers let one `[patch]` table carry both; matching is by
/// `package` name plus major version, so version 6 and unrelated crates are
/// left untouched.
pub fn distinct_patch_identifiers_patch_each_major_version() {
    assert_eq!(LISTING_5_7[0].identifier, "nom4");
    assert_eq!(LISTING_5_7[0].package, "nom");
    assert_eq!(LISTING_5_7[1].identifier, "nom5");
    assert_eq!(LISTING_5_7[1].package, "nom");

    assert_eq!(resolve_patch(&LISTING_5_7, "nom", 4), Some(LISTING_5_7[0]));
    assert_eq!(resolve_patch(&LISTING_5_7, "nom", 5), Some(LISTING_5_7[1]));
    assert_eq!(resolve_patch(&LISTING_5_7, "nom", 6), None);
    assert_eq!(resolve_patch(&LISTING_5_7, "serde", 4), None);
}

/// > A crate that depends on your crate will use only its own `[patch]` section
/// > (which may be empty), not that of your crate!
///
/// Patches are not part of the published API: a consumer with an empty patch
/// table resolves the original source even if the library's local manifest
/// patched it.
pub fn patches_belong_only_to_the_manifest_that_declares_them() {
    let library_patches = LISTING_5_7;
    assert!(resolve_patch(&library_patches, "nom", 4).is_some());

    let consumer_patches: [PatchEntry; 0] = [];
    assert_eq!(resolve_patch(&consumer_patches, "nom", 4), None);
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn distinct_patch_identifiers_patch_each_major_version_runs() {
        distinct_patch_identifiers_patch_each_major_version();
    }

    #[test]
    fn patches_belong_only_to_the_manifest_that_declares_them_runs() {
        patches_belong_only_to_the_manifest_that_declares_them();
    }
}
