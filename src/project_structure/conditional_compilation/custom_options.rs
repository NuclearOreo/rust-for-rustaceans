//! # Conditional Compilation — Custom Options
//!
//! > It’s also quite simple to add your own custom conditional compilation
//! > options. You just have to make sure that `--cfg=myoption` is passed to
//! > `rustc` when `rustc` compiles your crate. The easiest way to do this is to
//! > add your `--cfg` to the `RUSTFLAGS` environment variable. This can come in
//! > handy in CI, where you may want to customize your test suite depending on
//! > whether it’s being run on CI or on a dev machine: add `--cfg=ci` to
//! > `RUSTFLAGS` in your CI setup, and then use `cfg(ci)` and `cfg(not(ci))` in
//! > your code. Options set this way are also available in _Cargo.toml_
//! > dependencies.
//!
//! Modern rustc warns on `cfg` names it does not know (`unexpected_cfgs`), so
//! this crate's `build.rs` declares the custom option without enabling it:
//!
//! ```text
//! fn main() {
//!     println!("cargo::rustc-check-cfg=cfg(ci)");
//! }
//! ```
//!
//! (The manifest alternative is
//! `[lints.rust] unexpected_cfgs = { level = "warn", check-cfg = ['cfg(ci)'] }`.)
//!
//! The demo below compiles both branches and adapts to whichever build Cargo
//! chose:
//!
//! ```sh
//! cargo test
//! RUSTFLAGS='--cfg=ci' cargo test
//! ```
//!
//! In the first, `cfg(not(ci))` is compiled; in the second, `cfg(ci)` is. Both
//! must produce a passing suite.

/// The branch selected by `--cfg=ci` (or its absence).
pub fn ci_vs_local_behavior() -> &'static str {
    if cfg!(ci) { "ci" } else { "local" }
}

/// > add `--cfg=ci` to `RUSTFLAGS` in your CI setup, and then use `cfg(ci)` and
/// > `cfg(not(ci))` in your code.
///
/// Without `RUSTFLAGS` the local branch is selected; with
/// `RUSTFLAGS='--cfg=ci'` the CI branch is. The assertion is written inside
/// each `cfg` arm so the test passes in both builds and fails if the wrong arm
/// is compiled for the active cfg.
pub fn custom_cfg_options_select_between_ci_and_local() {
    #[cfg(ci)]
    assert_eq!(ci_vs_local_behavior(), "ci");
    #[cfg(not(ci))]
    assert_eq!(ci_vs_local_behavior(), "local");
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn custom_cfg_options_select_between_ci_and_local_runs() {
        custom_cfg_options_select_between_ci_and_local();
    }
}
