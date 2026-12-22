//! # Workspaces — Workspace Layout and Compilation Units
//!
//! > A _workspace_ is a collection of crates (often called _subcrates_) that are
//! > tied together by a toplevel _Cargo.toml_ file like the one shown in Listing
//! > 5-4.
//!
//! Listing 5-4: a workspace `Cargo.toml`
//!
//! ```toml
//! [workspace]
//! members = [
//!   "foo",
//!   "bar/one",
//!   "bar/two",
//! ]
//! ```
//!
//! > Those crates all have their own _Cargo.toml_ files in their own
//! > subdirectories, but they share a single _Cargo.lock_ file and a single
//! > output directory.
//!
//! > Want to check that they all compile? `cargo check` will check them all.
//! > Want to run all your tests? `cargo test` will test them all.
//!
//! > If you ever need to disambiguate, such as if two workspace crates both have
//! > a binary by the same name, use the `-p` flag (for package). If you are in
//! > the subdirectory for a particular workspace crate, you can pass
//! > `--workspace` to perform the command for the entire workspace instead.
//!
//! > Once you have a workspace-level _Cargo.toml_ with the array of workspace
//! > members, you can set your crates to depend on one another using path
//! > dependencies, as shown in Listing 5-5.
//!
//! Listing 5-5: intercrate dependencies among workspace crates
//!
//! ```toml
//! # bar/two/Cargo.toml
//! [dependencies]
//! one = { path = "../one" }
//! ```
//!
//! ```toml
//! # bar/one/Cargo.toml
//! [dependencies]
//! foo = { path = "../../foo" }
//! ```
//!
//! > Now if you make a change to the crate in _bar/two_ , then only that crate is
//! > re-compiled, since `foo` and _bar/one_ did not change. It may even be faster
//! > to compile your project from scratch, since the compiler does not need to
//! > evaluate your entire project source for optimization opportunities.
//!
//! The study crate is a single package and adds no subcrates, so the two
//! manifests stay TOML text. The Rust-side claim is the compilation-unit one:
//! [`WorkspaceCrate`] models Listing 5-5's dependency graph, and
//! [`WorkspaceCrate::rebuilds_for_change`] computes what a change forces Cargo
//! to recompile — the changed crate and its (transitive) dependents, never a
//! sibling that depends on nothing changed.

/// The three crates of Listings 5-4 and 5-5, in dependency order.
///
/// `bar/two` depends on `bar/one`, which depends on `foo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceCrate {
    /// The `foo` crate.
    Foo,
    /// The `bar/one` crate (package/dependency name `one`).
    BarOne,
    /// The `bar/two` crate.
    BarTwo,
}

impl WorkspaceCrate {
    /// Every crate in the workspace.
    pub const ALL: [Self; 3] = [Self::Foo, Self::BarOne, Self::BarTwo];

    /// The crates this crate directly depends on, per Listing 5-5.
    pub fn dependencies(self) -> &'static [Self] {
        match self {
            Self::Foo => &[],
            Self::BarOne => &[Self::Foo],
            Self::BarTwo => &[Self::BarOne],
        }
    }

    /// The crates Cargo must recompile after a change to `self`: `self` and
    /// every crate that transitively depends on it.
    ///
    /// A workspace turns a change's blast radius into a graph walk instead of
    /// "the whole crate".
    pub fn rebuilds_for_change(self) -> Vec<Self> {
        let mut rebuilds = vec![self];
        let mut index = 0;
        while index < rebuilds.len() {
            let changed = rebuilds[index];
            for candidate in Self::ALL {
                if candidate.dependencies().contains(&changed) && !rebuilds.contains(&candidate) {
                    rebuilds.push(candidate);
                }
            }
            index += 1;
        }
        rebuilds
    }
}

// ---------------------------------------------------------------------------
// Demos
// ---------------------------------------------------------------------------

/// > Now if you make a change to the crate in _bar/two_ , then only that crate is
/// > re-compiled, since `foo` and _bar/one_ did not change.
///
/// The leaf in the dependency graph recompiles alone; a change to its
/// dependency propagates down the reverse edges.
pub fn a_change_recompiles_the_crate_and_its_dependents() {
    assert_eq!(
        WorkspaceCrate::BarTwo.rebuilds_for_change(),
        vec![WorkspaceCrate::BarTwo],
        "changing the leaf recompiles only the leaf"
    );

    assert_eq!(
        WorkspaceCrate::BarOne.rebuilds_for_change(),
        vec![WorkspaceCrate::BarOne, WorkspaceCrate::BarTwo],
        "changing `bar/one` recompiles it and its dependent `bar/two`"
    );

    assert_eq!(
        WorkspaceCrate::Foo.rebuilds_for_change(),
        vec![
            WorkspaceCrate::Foo,
            WorkspaceCrate::BarOne,
            WorkspaceCrate::BarTwo,
        ],
        "changing `foo` recompiles every crate that depends on it"
    );
}

/// Listing 5-5 is a chain, not a clique: each crate names only its immediate
/// dependency, and the workspace manifest names directories rather than crate
/// names.
pub fn the_workspace_dependency_graph_is_the_manifest_chain() {
    assert_eq!(WorkspaceCrate::Foo.dependencies(), &[]);
    assert_eq!(
        WorkspaceCrate::BarOne.dependencies(),
        &[WorkspaceCrate::Foo]
    );
    assert_eq!(
        WorkspaceCrate::BarTwo.dependencies(),
        &[WorkspaceCrate::BarOne]
    );
    assert_eq!(
        WorkspaceCrate::ALL,
        [
            WorkspaceCrate::Foo,
            WorkspaceCrate::BarOne,
            WorkspaceCrate::BarTwo
        ]
    );
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn a_change_recompiles_the_crate_and_its_dependents_runs() {
        a_change_recompiles_the_crate_and_its_dependents();
    }

    #[test]
    fn the_workspace_dependency_graph_is_the_manifest_chain_runs() {
        the_workspace_dependency_graph_is_the_manifest_chain();
    }
}
