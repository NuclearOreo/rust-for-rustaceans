//! # Conditional Compilation — Conditional Dependencies
//!
//! > While `cfg` conditions are usually used to customize code, some can also be
//! > used to customize dependencies. For example, the dependency `winrt` usually
//! > makes sense only on Windows, and the `nix` crate is probably useful only on
//! > Unix-based platforms. Listing 5-9 gives an example of how you can use `cfg`
//! > conditions for this:
//!
//! Listing 5-9: conditional dependencies
//!
//! ```toml
//! [target.'cfg(windows)'.dependencies]
//! winrt = "0.7"
//! [target.'cfg(unix)'.dependencies]
//! nix = "0.17"
//! ```
//!
//! > Here, we specify that `winrt` version 0.7 should be considered a dependency
//! > only under `cfg(windows)` (so, on Windows), and `nix` version 0.17 only under
//! > `cfg(unix)` (so, on Linux, macOS, and other Unix-based platforms). One thing
//! > to keep in mind is that the `[dependencies]` section is evaluated very early
//! > in the build process, when only certain `cfg` options are available. In
//! > particular, feature and context options are not yet available at this point,
//! > so you cannot use this syntax to pull in dependencies based on features and
//! > contexts. You can, however, use any `cfg` that depends only on the target
//! > specification or architecture, as well as any options explicitly set by
//! > tools that call into `rustc` (like `cfg(miri)` ).
//!
//! > **NOTE** _While we’re on the topic of dependency specifications, I highly
//! > recommend that you set up your CI infrastructure to perform basic auditing
//! > of your dependencies using tools like_ _`cargo-deny` and `cargoaudit` . These
//! > tools will detect cases where you transitively depend on multiple major
//! > versions of a given dependency, where you depend on crates that are
//! > unmaintained or have known security vulnerabilities, or where you use
//! > licenses that you may want to avoid. Using such a tool is a great way to
//! > raise the quality of your codebase in an automated way!_
//!
//! This study crate adds no dependencies (chapters 1–7 stay dependency-free),
//! so Listing 5-9 stays TOML text. [`CfgOptionKind`] models which of the
//! section's option categories are available when Cargo evaluates the
//! `[dependencies]` tables.

/// The six kinds of `cfg` option the section walks through, plus the custom
/// options set through `RUSTFLAGS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CfgOptionKind {
    /// `feature = "name"`.
    Feature,
    /// `unix`, `windows`, `target_os = "..."`, `target_family = "..."`.
    OperatingSystem,
    /// `test`, `doc`, `doctest`, `debug_assertions`.
    Context,
    /// Options set by tools such as `miri` and `clippy`.
    Tool,
    /// `target_arch`, `target_feature`, `target_endian`, `target_pointer_width`.
    Architecture,
    /// `target_env = "..."`.
    Compiler,
    /// `--cfg=...` passed through `RUSTFLAGS`.
    Custom,
}

impl CfgOptionKind {
    /// Whether Cargo can evaluate this option in a
    /// `[target.'cfg(...)'.dependencies]` table.
    ///
    /// > the `[dependencies]` section is evaluated very early in the build
    /// > process, when only certain `cfg` options are available. In particular,
    /// > feature and context options are not yet available at this point ...
    /// > You can, however, use any `cfg` that depends only on the target
    /// > specification or architecture, as well as any options explicitly set by
    /// > tools that call into `rustc` (like `cfg(miri)` ).
    pub fn available_to_dependency_tables(self) -> bool {
        match self {
            Self::Feature | Self::Context => false,
            Self::OperatingSystem
            | Self::Tool
            | Self::Architecture
            | Self::Compiler
            | Self::Custom => true,
        }
    }
}

/// > you cannot use this syntax to pull in dependencies based on features and
/// > contexts. You can, however, use any `cfg` that depends only on the target
/// > specification or architecture, as well as any options explicitly set by
/// > tools that call into `rustc` (like `cfg(miri)` ).
///
/// `Options set this way are also available in Cargo.toml dependencies` adds
/// the `RUSTFLAGS`-provided custom options to the allowed group.
pub fn conditional_dependencies_only_use_early_cfg_options() {
    assert!(!CfgOptionKind::Feature.available_to_dependency_tables());
    assert!(!CfgOptionKind::Context.available_to_dependency_tables());

    assert!(CfgOptionKind::OperatingSystem.available_to_dependency_tables());
    assert!(CfgOptionKind::Architecture.available_to_dependency_tables());
    assert!(CfgOptionKind::Compiler.available_to_dependency_tables());
    assert!(CfgOptionKind::Tool.available_to_dependency_tables());
    assert!(CfgOptionKind::Custom.available_to_dependency_tables());
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn conditional_dependencies_only_use_early_cfg_options_runs() {
        conditional_dependencies_only_use_early_cfg_options();
    }
}
