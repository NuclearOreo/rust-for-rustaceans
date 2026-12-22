//! # Workspaces
//!
//! > Crates play many roles in Rust—they are the vertices in the dependency
//! > graph, the boundaries for trait coherence, and the scopes for compilation
//! > features. Because of this, each crate is managed as a single compilation
//! > unit; the Rust compiler treats a crate more or less as one big source file
//! > compiled as one chunk that is ultimately turned into a single binary output
//! > (either a binary or a library).
//!
//! > While this simplifies many aspects of the compiler, it also means that large
//! > crates can be painful to work with. If you change a unit test, a comment, or
//! > a type in one part of your application, the compiler must reevaluate the
//! > entire crate to determine what, if anything, changed. ... the size of your
//! > crate is a big factor in how long your project takes to compile.
//!
//! > For this reason, as your project grows, you may want to split it into
//! > multiple crates that internally depend on one another. Cargo has just the
//! > feature you need to make this convenient: workspaces. A _workspace_ is a
//! > collection of crates (often called _subcrates_) that are tied together by a
//! > toplevel _Cargo.toml_ file like the one shown in Listing 5-4.
//!
//! > The `members` array is a list of directories that each contain a crate in
//! > the workspace. Those crates all have their own _Cargo.toml_ files in their
//! > own subdirectories, but they share a single _Cargo.lock_ file and a single
//! > output directory. The crate names don’t need to match the entry in
//! > `members`. It is common, but not required, that crates in a workspace share
//! > a name prefix, usually chosen as the name of the “main” crate. For example,
//! > in the `tokio` crate, the members are called `tokio`, `tokio-test`,
//! > `tokio-macros`, and so on.
//!
//! > Perhaps the most important feature of workspaces is that you can interact
//! > with all of the workspace’s members by invoking `cargo` in the root of the
//! > workspace. Want to check that they all compile? `cargo check` will check
//! > them all. Want to run all your tests? `cargo test` will test them all. ...
//! >
//! > **NOTE** _Cargo commands will generally do the “right thing” in a
//! > workspace. If you ever need to disambiguate, such as if two workspace crates
//! > both have a binary by the same name, use the `-p` flag (for package). If you
//! > are in the subdirectory for a particular workspace crate, you can pass
//! > `--workspace` to perform the command for the entire workspace instead._
//!
//! > Now if you make a change to the crate in _bar/two_ , then only that crate is
//! > re-compiled, since `foo` and _bar/one_ did not change.
//!
//! The section splits into the workspace layout and the gotcha with
//! intra-workspace dependencies:
//!
//! | Module | Book topic | What it pins down |
//! | --- | --- | --- |
//! | [`layout`] | Listing 5-4, Listing 5-5, workspace commands, compilation units | the `members` array, shared `Cargo.lock` and target directory, `cargo test`/`-p`/`--workspace`, path dependencies between members, and a model of recompiling the changed crate plus its dependents (not unrelated siblings) |
//! | [`intra_workspace_dependencies`] | *Specifying Intra-Workspace Dependencies* | path dependencies only for unpublished changes; a path-vs-version mismatch makes two same-named `foo::Type`s distinct types (`E0308`); testing both configurations in CI |

pub mod intra_workspace_dependencies;
pub mod layout;
