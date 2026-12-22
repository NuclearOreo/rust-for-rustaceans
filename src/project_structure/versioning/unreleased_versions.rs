//! # Versioning — Unreleased Versions
//!
//! > Rust considers version numbers even when the source of a dependency is a
//! > directory or a Git repository. This means that semantic versioning is
//! > important even when you have not yet published a release to _crates.io_ ; it
//! > matters what version is listed in your _Cargo.toml_ between releases. The
//! > semantic versioning standard does not dictate how to handle this case, but
//! > I’ll provide a workflow that works decently well without being too onerous.
//!
//! > After you’ve published a release, immediately update the version number in
//! > your _Cargo.toml_ to the next patch version with a suffix like _-alpha.1_ .
//! > If you just released 2.0.3, make the new version 2.0.4-alpha.1. If you just
//! > released an alpha, increment the alpha number instead.
//!
//! > As you make changes to the code between releases, keep an eye out for
//! > additive or breaking changes. If one happens, and the corresponding version
//! > number has not changed since the last release, increment it. For example, if
//! > the last released version is 2.0.3, the current version is 2.0.4-alpha.2,
//! > and you make an additive change, make the version with the change
//! > 2.1.0alpha.1. If you made a breaking change, it becomes 3.0.0-alpha.1
//! > instead. If the corresponding version increase has already been made, just
//! > increment the alpha number.
//!
//! > When you make a release, remove the suffix (unless you want to do a
//! > prerelease), then publish, and start from the top.
//!
//! > This process is effective because it makes two common workflows work much
//! > better. First, imagine that a developer depends on major version 2 of your
//! > crate, but they need a feature that’s currently available only in Git. Then
//! > you commit a breaking change. If you don’t increase the major version at
//! > the same time, their code will suddenly fail in unexpected ways ... If you
//! > follow the procedure laid out here, they’ll instead be notified by Cargo
//! > that a breaking change has occurred, and they’ll have to either resolve that
//! > or pin a specific commit.
//!
//! > Next, imagine that a developer needs a feature they just contributed to
//! > your crate, but which isn’t part of any released version of your crate yet.
//! > ... If you do not increment the major version number in Git, this developer
//! > has no way to communicate that their project now relies on the feature that
//! > was just merged. ... If, on the other hand, the developer can increment the
//! > minor version number for the Git dependency, then Cargo will realize that
//! > the old checkout is outdated.
//!
//! [`next_version_after_release`] and [`version_after_change`] implement that
//! workflow on [`Version`], and the demos walk through the book's exact
//! `2.0.3` → `2.0.4-alpha.2` → `2.1.0-alpha.1` → `3.0.0-alpha.1` example.

use super::semver::{Change, Version};

/// The version to write into `Cargo.toml` immediately after `released` was
/// published.
///
/// A stable release starts the next patch at `-alpha.1`; an alpha release just
/// increments its alpha number.
pub fn next_version_after_release(released: Version) -> Version {
    if let Some(alpha) = released.alpha {
        Version::alpha(released.major, released.minor, released.patch, alpha + 1)
    } else {
        Version::alpha(released.major, released.minor, released.patch + 1, 1)
    }
}

/// Applies a change to the unreleased `current` version relative to
/// `last_release`.
///
/// If the change requires a bump that `current` does not yet carry, move to
/// that bump's `-alpha.1`; otherwise just increment the current alpha number.
pub fn version_after_change(last_release: Version, current: Version, change: Change) -> Version {
    let required = last_release.without_alpha().bumped(change);
    let current_base = current.without_alpha();

    if current_base >= required {
        Version::alpha(
            current.major,
            current.minor,
            current.patch,
            current.alpha.unwrap_or(0) + 1,
        )
    } else {
        Version::alpha(required.major, required.minor, required.patch, 1)
    }
}

// ---------------------------------------------------------------------------
// Demos
// ---------------------------------------------------------------------------

/// > If you just released 2.0.3, make the new version 2.0.4-alpha.1. ... if the
/// > last released version is 2.0.3, the current version is 2.0.4-alpha.2, and
/// > you make an additive change, make the version with the change 2.1.0-alpha.1.
/// > If you made a breaking change, it becomes 3.0.0-alpha.1 instead. If the
/// > corresponding version increase has already been made, just increment the
/// > alpha number.
pub fn unreleased_workflow_matches_the_book_examples() {
    let last_release = Version::new(2, 0, 3);

    let mut current = next_version_after_release(last_release);
    assert_eq!(current.to_string(), "2.0.4-alpha.1");

    // A fix matches the already-bumped patch: only alpha increments.
    current = version_after_change(last_release, current, Change::Fix);
    assert_eq!(current.to_string(), "2.0.4-alpha.2");

    // An additive change moves from 2.0.4-alpha.2 to 2.1.0-alpha.1.
    current = version_after_change(last_release, current, Change::Additive);
    assert_eq!(current.to_string(), "2.1.0-alpha.1");

    // The minor bump is already made: another additive change increments alpha.
    current = version_after_change(last_release, current, Change::Additive);
    assert_eq!(current.to_string(), "2.1.0-alpha.2");

    // A breaking change moves to 3.0.0-alpha.1.
    current = version_after_change(last_release, current, Change::Breaking);
    assert_eq!(current.to_string(), "3.0.0-alpha.1");
}

/// > When you make a release, remove the suffix (unless you want to do a
/// > prerelease), then publish, and start from the top.
///
/// Releasing strips `-alpha.N`; the next cycle either increments an alpha that
/// was itself published or starts a fresh patch alpha after a stable release.
pub fn releasing_strips_the_suffix_and_starts_the_next_cycle() {
    let ready = Version::alpha(2, 1, 0, 2);
    let released = ready.without_alpha();
    assert_eq!(released.to_string(), "2.1.0");

    // Releasing an alpha starts the next alpha of the same version.
    let after_alpha_release = next_version_after_release(Version::alpha(2, 0, 4, 1));
    assert_eq!(after_alpha_release.to_string(), "2.0.4-alpha.2");

    // Releasing a stable version starts the next patch at alpha.1.
    let after_stable_release = next_version_after_release(released);
    assert_eq!(after_stable_release.to_string(), "2.1.1-alpha.1");
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn unreleased_workflow_matches_the_book_examples_runs() {
        unreleased_workflow_matches_the_book_examples();
    }

    #[test]
    fn releasing_strips_the_suffix_and_starts_the_next_cycle_runs() {
        releasing_strips_the_suffix_and_starts_the_next_cycle();
    }
}
