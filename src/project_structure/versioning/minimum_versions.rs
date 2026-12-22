//! # Versioning — MSRV and Minimal Dependency Versions
//!
//! # Minimum Supported Rust Version
//!
//! > The first Rust-ism is the _minimum supported Rust version (MSRV)_ . There is
//! > much debate in the Rust community about what policy projects should adhere
//! > to when it comes to their MSRV and versioning, and there’s no truly good
//! > answer. ...
//!
//! > There are two techniques crate authors can use to make life a little easier
//! > for users in this position. The first is to establish an MSRV policy
//! > promising that new versions of a crate will always compile with any stable
//! > release from the last _X_ months. ...
//!
//! > The second technique is to make sure to increase the minor version number of
//! > your crate any time that the MSRV changes. So, if you release version 2.7.0
//! > of your crate and that increases your MSRV from Rust 1.44 to Rust 1.45, then
//! > a project that is stuck on 1.44 and that depends on your crate can use the
//! > dependency version specifier `version = "2, <2.7"` to keep the project
//! > working until it can move on to Rust 1.45. It’s important that you increment
//! > the minor version, not just the patch version, so that you can still issue
//! > critical security fixes for the previous MSRV release by doing another patch
//! > release if necessary.
//!
//! > Some projects take their MSRV support so seriously that they consider an MSRV
//! > change a breaking change and increment the major version number. ...
//!
//! # Minimal Dependency Versions
//!
//! > When you first add a dependency, it’s not always clear what version
//! > specifier you should give that dependency. Programmers commonly choose the
//! > latest version, or just the current major version, but chances are that both
//! > of those choices are wrong. ...
//!
//! > First, consider the case where you add a dependency on `hugs = "1.7.3"` , the
//! > latest published version. Now imagine that a developer somewhere depends on
//! > your crate, but they also depend on some other crate, `foo` , that itself
//! > depends on `hugs` . Further imagine that the author of `foo` is really
//! > careful about their MSRV policy, so they depend on `hugs = "1, <1.6"` . Here,
//! > you’ll run into trouble. When Cargo sees `hugs = "1.7.3"` , it considers only
//! > versions `>=1.7` . But then it sees that `foo` ’s dependency on `hugs`
//! > requires `<1.6` , so it gives up and reports that there is no version of
//! > `hugs` compatible with all the requirements.
//!
//! > Is the solution to use `hugs = "1"` instead, then? No, that’s not quite right
//! > either. It could be that your code truly does depend on something that was
//! > added only in `hugs 1.6` , so while `1.6.2` would be fine, `1.5.6` would not
//! > be. You wouldn’t notice this if you were only ever compiling your crate in
//! > situations where a newer version ends up getting used, but if some crate in
//! > the dependency graph specifies `hugs = "1, <1.5"` , your crate would not
//! > compile!
//!
//! > The right strategy is to list the earliest version that has all the things
//! > your crate depends on and to make sure that this remains the case even as
//! > you add new code to your crate. But how do you establish that beyond
//! > trawling the changelogs, or through trial and error? Your best bet is to use
//! > Cargo’s unstable `-Zminimal-versions` flag, which makes your crate use the
//! > minimum acceptable version for all dependencies, rather than the maximum.
//! > Then, set all your dependencies to just the latest major version number, try
//! > to compile, and add a minor version to any dependencies that don’t. Rinse and
//! > repeat until everything compiles fine, and you now have your minimum version
//! > requirements!
//!
//! > It’s worth noting that, like with MSRV, minimal version checking faces an
//! > ecosystem adoption problem. ... This makes the Cargo minimal versions flag
//! > hard to use in practice (and is why it’s still unstable).
//!
//! [`VersionReq`] models the half-open version ranges Cargo's caret and
//! comma-separated requirements produce for the book's examples: `hugs = "1.7.3"`
//! is `[1.7.3, 2.0.0)`, `"1, <1.6"` is `[1.0.0, 1.6.0)`, and under
//! `-Zminimal-versions` the resolved version is the range's lower bound.

use super::semver::Version;

/// A half-open dependency requirement: `lower_inclusive <= version <
/// upper_exclusive`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VersionReq {
    /// Smallest version allowed by the requirement.
    pub lower_inclusive: Version,
    /// First version no longer allowed.
    pub upper_exclusive: Version,
}

impl VersionReq {
    /// Cargo's bare version requirement (`"1.7.3"`, `"1"`): caret semantics,
    /// compatible with the leftmost non-zero component.
    pub const fn caret(lower: Version) -> Self {
        let upper = if lower.major > 0 {
            Version::new(lower.major + 1, 0, 0)
        } else if lower.minor > 0 {
            Version::new(0, lower.minor + 1, 0)
        } else {
            Version::new(0, 0, lower.patch + 1)
        };
        Self {
            lower_inclusive: lower,
            upper_exclusive: upper,
        }
    }

    /// The bare major requirement `hugs = "1"`: `[1.0.0, 2.0.0)`.
    pub const fn major(major: u32) -> Self {
        Self::caret(Version::new(major, 0, 0))
    }

    /// The combined requirement `version = "2, <2.7"`: major 2, but strictly
    /// below `less_than`.
    pub const fn in_major_below(major: u32, less_than: Version) -> Self {
        Self {
            lower_inclusive: Version::new(major, 0, 0),
            upper_exclusive: less_than,
        }
    }

    /// Whether this requirement accepts `version`.
    pub fn allows(self, version: Version) -> bool {
        self.lower_inclusive <= version && version < self.upper_exclusive
    }

    /// Whether two requirements share at least one version.
    pub fn intersects(self, other: Self) -> bool {
        self.lower_inclusive < other.upper_exclusive && other.lower_inclusive < self.upper_exclusive
    }

    /// The version Cargo picks under `-Zminimal-versions`: the lower bound.
    pub const fn minimum_version(self) -> Version {
        self.lower_inclusive
    }
}

// ---------------------------------------------------------------------------
// Demos
// ---------------------------------------------------------------------------

/// > if you release version 2.7.0 of your crate and that increases your MSRV
/// > from Rust 1.44 to Rust 1.45, then a project that is stuck on 1.44 and that
/// > depends on your crate can use the dependency version specifier
/// > `version = "2, <2.7"` to keep the project working until it can move on to
/// > Rust 1.45.
///
/// Because the MSRV change was a minor bump, the previous MSRV line can still
/// receive a `2.6.x` patch while `2.7.0` is excluded.
pub fn msrv_bump_can_be_capped_with_a_range_requirement() {
    let msrv_increasing_release = Version::new(2, 7, 0);
    let pin = VersionReq::in_major_below(2, msrv_increasing_release);

    assert!(pin.allows(Version::new(2, 6, 9)));
    assert!(!pin.allows(msrv_increasing_release));
    assert!(!pin.allows(Version::new(3, 0, 0)));
}

/// > When Cargo sees `hugs = "1.7.3"` , it considers only versions `>=1.7` .
/// > But then it sees that `foo` ’s dependency on `hugs` requires `<1.6` , so it
/// > gives up and reports that there is no version of `hugs` compatible with all
/// > the requirements.
///
/// A lower `1.5.6` requirement leaves an overlap with the older-MSRV pin.
pub fn latest_dependency_requirement_can_conflict_with_an_older_pin() {
    let latest = VersionReq::caret(Version::new(1, 7, 3));
    let older_pin = VersionReq::in_major_below(1, Version::new(1, 6, 0));

    assert!(!latest.intersects(older_pin));
    assert!(latest.allows(Version::new(1, 7, 3)));
    assert!(!latest.allows(Version::new(1, 7, 2)));
    assert!(older_pin.allows(Version::new(1, 5, 6)));
    assert!(!older_pin.allows(Version::new(1, 6, 0)));

    let compatible = VersionReq::caret(Version::new(1, 5, 6));
    assert!(compatible.intersects(older_pin));
    assert_eq!(compatible.minimum_version(), Version::new(1, 5, 6));
}

/// > Is the solution to use `hugs = "1"` instead, then? No, that’s not quite
/// > right either. It could be that your code truly does depend on something that
/// > was added only in `hugs 1.6` ...
///
/// Under `-Zminimal-versions`, `"1"` resolves to `1.0.0`, which does not satisfy
/// the `1.6.0` the code actually needs; listing the earliest working version
/// makes minimal resolution pick `1.6.0`.
pub fn major_only_requirement_resolves_below_what_the_code_needs() {
    let too_loose = VersionReq::major(1);
    let actually_needed = VersionReq::caret(Version::new(1, 6, 0));

    assert_eq!(too_loose.minimum_version(), Version::new(1, 0, 0));
    assert!(!actually_needed.allows(too_loose.minimum_version()));

    let earliest_working = VersionReq::caret(Version::new(1, 6, 0));
    assert_eq!(earliest_working.minimum_version(), Version::new(1, 6, 0));
    assert!(earliest_working.allows(Version::new(1, 6, 2)));
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn msrv_bump_can_be_capped_with_a_range_requirement_runs() {
        msrv_bump_can_be_capped_with_a_range_requirement();
    }

    #[test]
    fn latest_dependency_requirement_can_conflict_with_an_older_pin_runs() {
        latest_dependency_requirement_can_conflict_with_an_older_pin();
    }

    #[test]
    fn major_only_requirement_resolves_below_what_the_code_needs_runs() {
        major_only_requirement_resolves_below_what_the_code_needs();
    }
}
