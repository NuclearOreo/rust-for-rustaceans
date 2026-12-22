//! # Workspaces — Specifying Intra-Workspace Dependencies
//!
//! > The most obvious way to specify that one crate in a workspace depends on
//! > another is to use the path specifier, as shown in Listing 5-5. However, if
//! > your individual subcrates are intended for public consumption, you may want
//! > to use _version_ specifiers instead.
//!
//! > Say you have a crate that depends on a Git version of the `one` crate from
//! > the `bar` workspace in Listing 5-5 with `one = { git = ". . ." }` , and a
//! > released version of `foo` (also from `bar`) with `foo = "1.0.0"` . Cargo will
//! > dutifully fetch the `one` Git repository, which holds the entire `bar`
//! > workspace, and see that `one` in turn depends on `foo` , located at
//! > _../../foo_ inside the workspace. But Cargo doesn’t know that the released
//! > version `foo = "1.0.0"` and the `foo` in the Git repository are the same
//! > crate! It considers them two separate dependencies that just happen to have
//! > the same name.
//!
//! > You may already see where this is going. If you try to use any type from
//! > `foo` ( `1.0.0` ) with an API from `one` that accepts a type from `foo` , the
//! > compiler will reject the code. Even though the types have the same name, the
//! > compiler can’t know that they are the same underlying type. And the user
//! > will be thoroughly confused, since the compiler will say something like
//! > “expected `foo::Type` , got `foo::Type` .”
//!
//! > The best way to mitigate this problem is to use path dependencies between
//! > subcrates only if they depend on unpublished changes. As long as `one` works
//! > with `foo 1.0.0` , it should list `foo = "1.0.0"` in its dependencies. Only
//! > if you make a change to `foo` that `one` needs should you change `one` to
//! > use a path dependency. And once you release a new version of `foo` that `one`
//! > can depend on, you should remove the path dependency again.
//!
//! > This approach also has its shortcomings. Now if you change `foo` and then
//! > run the tests for `one` , you’ll see that `one` will be tested using the old
//! > `foo` , which may not be what you expected. You’ll probably want to configure
//! > your continuous integration infrastructure to test each subcrate both with
//! > the latest released versions of the other subcrates and with all of them
//! > configured to use path dependencies.
//!
//! Two sources for a crate with the same name are two crates. The stand-in
//! modules below repeat Chapter 3's major-version example in the workspace
//! shape: `foo_released` is the published `foo 1.0.0`, `foo_workspace` is the
//! `foo` inside the Git checkout of `bar`, and `one` is built against the
//! workspace copy.
//!
//! The manifests the book is describing:
//!
//! ```toml
//! # bar/two/Cargo.toml — fetching one from git
//! [dependencies]
//! one = { git = "https://example.invalid/bar" }
//! foo = "1.0.0"
//! ```
//!
//! ```toml
//! # bar/one/Cargo.toml — its path to the workspace foo
//! [dependencies]
//! foo = { path = "../../foo" }
//! ```
//!
//! And the mitigation's rule for `bar/one/Cargo.toml`:
//!
//! ```toml
//! # While `one` works with the published `foo`:
//! [dependencies]
//! foo = "1.0.0"
//!
//! # Only while `one` needs an unpublished change to `foo`:
//! # foo = { path = "../../foo" }
//! ```

use std::any::type_name;
use std::mem::size_of;

// ---------------------------------------------------------------------------
// Stand-ins for the two `foo`s and the `one` built against the workspace one
// ---------------------------------------------------------------------------

/// Stands in for the released `foo = "1.0.0"` Cargo fetches separately.
pub mod foo_released {
    /// The published `foo::Type`.
    #[derive(Debug, PartialEq, Eq)]
    pub struct Type(pub u32);
}

/// Stands in for the `foo` inside the fetched `bar` workspace.
pub mod foo_workspace {
    /// The workspace's `foo::Type`: same name and field, a different crate.
    #[derive(Debug, PartialEq, Eq)]
    pub struct Type(pub u32);
}

/// Stands in for `one`, whose API takes its path-dependency `foo::Type`.
pub mod one {
    use super::foo_workspace::Type;

    /// Accepts the workspace's `foo::Type` and returns its payload.
    pub fn takes_foo_type(value: Type) -> u32 {
        value.0
    }
}

// ---------------------------------------------------------------------------
// Demos
// ---------------------------------------------------------------------------

/// > Even though the types have the same name, the compiler can’t know that they
/// > are the same underlying type.
///
/// `foo_released::Type` and `foo_workspace::Type` have the same name, the same
/// single `u32` field, and the same layout — and are still different types.
///
/// ```compile_fail,E0308
/// use rust_for_rustaceans::project_structure::workspaces::intra_workspace_dependencies::{
///     foo_released, one,
/// };
///
/// let published = foo_released::Type(1);
/// let _ = one::takes_foo_type(published);
/// ```
///
/// The matching workspace copy is accepted:
///
/// ```
/// use rust_for_rustaceans::project_structure::workspaces::intra_workspace_dependencies::{
///     foo_workspace, one,
/// };
///
/// assert_eq!(one::takes_foo_type(foo_workspace::Type(1)), 1);
/// ```
pub fn the_same_named_type_from_two_sources_is_two_types() {
    assert_eq!(
        size_of::<foo_released::Type>(),
        size_of::<foo_workspace::Type>()
    );
    assert_ne!(
        type_name::<foo_released::Type>(),
        type_name::<foo_workspace::Type>()
    );

    // Each source's own `Type` works with APIs built against that source.
    let from_workspace = foo_workspace::Type(7);
    assert_eq!(one::takes_foo_type(from_workspace), 7);
    let from_release = foo_released::Type(7);
    assert_eq!(from_release.0, 7);
}

/// How a subcrate should declare a sibling it works with, per the mitigation
/// paragraph: published version by default, path dependency only while an
/// unpublished change is needed, then back to the version once released.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SiblingDependency {
    /// `foo = "1.0.0"` — the sibling works with the released crate.
    Published(&'static str),
    /// `foo = { path = "../../foo" }` — unpublished sibling changes.
    Path(&'static str),
}

impl SiblingDependency {
    /// The book's rule for `one`'s dependency on `foo`.
    pub fn for_sibling(needs_unpublished_change: bool) -> Self {
        if needs_unpublished_change {
            Self::Path("../../foo")
        } else {
            Self::Published("1.0.0")
        }
    }
}

/// > As long as `one` works with `foo 1.0.0` , it should list `foo = "1.0.0"` in
/// > its dependencies. Only if you make a change to `foo` that `one` needs should
/// > you change `one` to use a path dependency. And once you release a new version
/// > of `foo` that `one` can depend on, you should remove the path dependency
/// > again.
///
/// The decision is a property of the sibling's API, not of the workspace: when
/// the unpublished change is released, the path dependency goes away.
pub fn path_dependencies_are_only_for_unpublished_changes() {
    assert_eq!(
        SiblingDependency::for_sibling(false),
        SiblingDependency::Published("1.0.0")
    );
    assert_eq!(
        SiblingDependency::for_sibling(true),
        SiblingDependency::Path("../../foo")
    );

    // Releasing the change flips the declaration back without touching `one`
    // beyond its manifest.
    let before_release = SiblingDependency::for_sibling(true);
    assert!(matches!(before_release, SiblingDependency::Path(_)));
    let after_release = SiblingDependency::for_sibling(false);
    assert!(matches!(after_release, SiblingDependency::Published(_)));
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn the_same_named_type_from_two_sources_is_two_types_runs() {
        the_same_named_type_from_two_sources_is_two_types();
    }

    #[test]
    fn path_dependencies_are_only_for_unpublished_changes_runs() {
        path_dependencies_are_only_for_unpublished_changes();
    }
}
