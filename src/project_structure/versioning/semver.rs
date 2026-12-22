//! # Versioning — Semantic Versioning Basics
//!
//! > All Rust crates are versioned and are expected to follow Cargo’s
//! > implementation of semantic versioning. _Semantic versioning_ dictates the
//! > rules for what kinds of changes require what kinds of version increases and
//! > for which versions are considered compatible, and in what ways. The RFC 1105
//! > standard itself is well worth reading (it’s not horribly technical), but to
//! > summarize, it differentiates between three kinds of changes: breaking
//! > changes, which require a major version change; additions, which require a
//! > minor version change; and bug fixes, which require only a patch version
//! > change.
//!
//! [`Version`] is a small model of the versions used in this section. It covers
//! `major.minor.patch` plus the `-alpha.N` prerelease suffix from *Unreleased
//! Versions*; it is not a general SemVer parser.

use std::cmp::Ordering;
use std::fmt;

/// The three kinds of change in RFC 1105's summary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// Requires a major version change.
    Breaking,
    /// Requires a minor version change.
    Additive,
    /// Requires only a patch version change.
    Fix,
}

/// A semantic version in the shape used by the book's examples:
/// `major.minor.patch` with an optional `-alpha.N` prerelease.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Version {
    /// Major version.
    pub major: u32,
    /// Minor version.
    pub minor: u32,
    /// Patch version.
    pub patch: u32,
    /// Prerelease `alpha` number, if this is `-alpha.N`.
    pub alpha: Option<u32>,
}

impl Version {
    /// A stable `major.minor.patch` version.
    pub const fn new(major: u32, minor: u32, patch: u32) -> Self {
        Self {
            major,
            minor,
            patch,
            alpha: None,
        }
    }

    /// A prerelease `major.minor.patch-alpha.N` version.
    pub const fn alpha(major: u32, minor: u32, patch: u32, alpha: u32) -> Self {
        Self {
            major,
            minor,
            patch,
            alpha: Some(alpha),
        }
    }

    /// The same version without its `-alpha.N` suffix.
    pub const fn without_alpha(self) -> Self {
        Self {
            major: self.major,
            minor: self.minor,
            patch: self.patch,
            alpha: None,
        }
    }

    /// Applies one of the three RFC 1105 change kinds to this stable release.
    pub const fn bumped(self, change: Change) -> Self {
        match change {
            Change::Breaking => Self::new(self.major + 1, 0, 0),
            Change::Additive => Self::new(self.major, self.minor + 1, 0),
            Change::Fix => Self::new(self.major, self.minor, self.patch + 1),
        }
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
            .then_with(|| match (self.alpha, other.alpha) {
                (None, None) => Ordering::Equal,
                // A stable release sorts after its prereleases.
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(left), Some(right)) => left.cmp(&right),
            })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if let Some(alpha) = self.alpha {
            write!(f, "-alpha.{alpha}")?;
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Demos
// ---------------------------------------------------------------------------

/// > breaking changes, which require a major version change; additions, which
/// > require a minor version change; and bug fixes, which require only a patch
/// > version change.
///
/// Applying each kind to a stable release zeroes the less-significant parts,
/// exactly as Cargo's version ordering expects.
pub fn semver_change_kinds_match_version_bumps() {
    let released = Version::new(2, 7, 0);

    assert_eq!(released.bumped(Change::Fix).to_string(), "2.7.1");
    assert_eq!(released.bumped(Change::Additive).to_string(), "2.8.0");
    assert_eq!(released.bumped(Change::Breaking).to_string(), "3.0.0");
}

/// Prereleases sort before the release they precede, and alpha numbers sort
/// numerically — the ordering the unreleased-version workflow relies on.
pub fn prerelease_suffixes_sort_before_their_release() {
    let earlier = Version::alpha(2, 0, 4, 1);
    let later = Version::alpha(2, 0, 4, 2);
    let stable = Version::new(2, 0, 4);

    assert!(Version::new(2, 0, 3) < earlier);
    assert!(earlier < later);
    assert!(later < stable);
    assert_eq!(earlier.without_alpha(), stable);
    assert_eq!(later.to_string(), "2.0.4-alpha.2");
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn semver_change_kinds_match_version_bumps_runs() {
        semver_change_kinds_match_version_bumps();
    }

    #[test]
    fn prerelease_suffixes_sort_before_their_release_runs() {
        prerelease_suffixes_sort_before_their_release();
    }
}
