//! # Conditional Compilation — Option Categories and `cfg_attr`
//!
//! # Feature options
//!
//! > You’ve already seen examples of these. Feature options take the form
//! > `feature = "name-of-feature"` and are considered true if the named feature
//! > is enabled. You can check for multiple features in a single condition using
//! > the combinators. For example, `any(feature = "f1", feature = "f2")` is true
//! > if either feature `f1` or feature `f2` is enabled.
//!
//! Feature gating itself is exercised in
//! [`features`](super::super::features), including `#[cfg(feature = "...")]`
//! and `cfg!`.
//!
//! # Operating-system options
//!
//! > These use key/value syntax with the key `target_os` and values like
//! > `windows` , `macos` , and `linux` . You can also specify a family of
//! > operating systems using `target_family` , which takes the value `windows` or
//! > `unix` . These are common enough that they have received their own named
//! > short forms, so you can use `cfg(windows)` and `cfg(unix)` directly. For
//! > example, if you wanted a particular code segment to be compiled only on
//! > macOS and Windows, you would write:
//! > `#[cfg(any(windows, target_os = "macos"))]` .
//!
//! # Context options
//!
//! > These let you tailor code to a particular compilation context. The most
//! > common of these is the `test` option, which is true only when the crate is
//! > being compiled under the test profile. Keep in mind that `test` is set only
//! > for the crate that is being tested, not for any of its dependencies. This
//! > also means that `test` is not set in your crate when running integration
//! > tests; it’s the integration tests that are compiled under the test profile,
//! > whereas your actual crate is compiled normally (that is, without `test`
//! > set). The same applies to the `doc` and `doctest` options, which are set
//! > only when building documentation or compiling doctests, respectively.
//! > There’s also the `debug_assertions` option, which is set in debug mode by
//! > default.
//!
//! The `debug_assertions` half is observed in
//! [`profiles`](super::super::project_configuration::profiles); this module
//! verifies `test` from both sides: the unit-test build has it set, while a
//! doctest links against the normally compiled library and sees it unset.
//!
//! # Tool options
//!
//! > Some tools, like clippy and Miri, set custom options (more on this later)
//! > that let you customize compilation when run under these tools. Usually,
//! > these options are named after the tool in question. For example, if you
//! > want a particular compute-intensive test not to run under Miri, you can
//! > give it the attribute `#[cfg_attr(miri, ignore)]` .
//!
//! # Architecture options
//!
//! > These let you compile based on the CPU instruction set the compiler is
//! > targeting. You can specify a particular architecture with `target_arch` ,
//! > which takes values like `x86` , `mips` , and `aarch64` , or you can specify
//! > a particular platform feature with `target_feature` , which takes values
//! > like `avx` or `sse2` . For very low-level code, you may also find the
//! > `target_endian` and `target_pointer_width` options useful.
//!
//! # Compiler options
//!
//! > These let you adapt your code to the platform ABI it is compiled against
//! > and are available through `target_env` with values like `gnu` , `msvc` ,
//! > and `musl` . For historical reasons, this value is often empty, especially
//! > on GNU platforms. You normally need this option only if you need to
//! > interface directly with the environment ABI, such as when linking against
//! > an ABI-specific symbol name using `#[link]` .
//!
//! # `cfg_attr` and `cfg!`
//!
//! > Rust also has `#[cfg_attr(condition, attribute)]` , which is compiled as
//! > `#[attribute]` if `condition` holds and is a no-op otherwise. You can also
//! > evaluate a `cfg` condition as a Boolean expression using the `cfg! (condition)`
//! > macro.

// ---------------------------------------------------------------------------
// Operating-system options
// ---------------------------------------------------------------------------

/// Reports the target OS selected by `cfg!(target_os = "...")`.
pub fn compile_time_os() -> &'static str {
    if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "linux") {
        "linux"
    } else if cfg!(windows) {
        "windows"
    } else {
        "other"
    }
}

/// > For example, if you wanted a particular code segment to be compiled only on
/// > macOS and Windows, you would write:
/// > `#[cfg(any(windows, target_os = "macos"))]` .
#[cfg(any(windows, target_os = "macos"))]
pub fn macos_or_windows_only() -> &'static str {
    "compiled for macOS or Windows"
}

/// > These are common enough that they have received their own named short
/// > forms, so you can use `cfg(windows)` and `cfg(unix)` directly.
///
/// The shorthand, key/value options, and target-family values all describe the
/// same compilation target consistently.
#[allow(clippy::assertions_on_constants)] // `cfg!` folds to a constant; the assertion is the demo
pub fn os_options_match_the_target_family() {
    assert_eq!(cfg!(unix), cfg!(target_family = "unix"));
    assert_eq!(cfg!(windows), cfg!(target_family = "windows"));
    assert_eq!(cfg!(windows), cfg!(target_os = "windows"));
    assert_eq!(compile_time_os() == "windows", cfg!(windows));
    assert_eq!(compile_time_os() == "macos", cfg!(target_os = "macos"));
    assert_eq!(compile_time_os() == "linux", cfg!(target_os = "linux"));

    #[cfg(any(windows, target_os = "macos"))]
    assert!(macos_or_windows_only().contains("macOS"));
}

// ---------------------------------------------------------------------------
// Context options
// ---------------------------------------------------------------------------

/// Reports whether *this crate* was compiled with `cfg(test)`.
pub fn compiled_for_test() -> bool {
    cfg!(test)
}

/// > The most common of these is the `test` option, which is true only when the
/// > crate is being compiled under the test profile.
///
/// The unit-test harness compiles this crate with `cfg(test)` set.
pub fn unit_tests_compile_the_crate_with_test_set() {
    assert!(compiled_for_test());
}

/// > `test` is not set in your crate when running integration tests; it’s the
/// > integration tests that are compiled under the test profile, whereas your
/// > actual crate is compiled normally (that is, without `test` set).
///
/// A doctest is likewise a separate crate linked against the normally compiled
/// library, so the library function reports `false` from inside a doctest:
///
/// ```
/// use rust_for_rustaceans::project_structure::conditional_compilation::options::compiled_for_test;
///
/// assert!(!compiled_for_test());
/// ```
pub fn doctests_use_the_normally_compiled_library() {}

// ---------------------------------------------------------------------------
// Tool options
// ---------------------------------------------------------------------------

/// A stand-in for the book's compute-intensive test: under Miri this test gets
/// the `#[ignore]` attribute via `#[cfg_attr(miri, ignore)]`, while an ordinary
/// `cargo test` runs it normally.
pub fn tool_options_let_miri_ignore_a_compute_heavy_test() {
    let sum: u32 = (1..=100).sum();
    assert_eq!(sum, 5050);
}

// ---------------------------------------------------------------------------
// Architecture options
// ---------------------------------------------------------------------------

fn target_arch_label() -> &'static str {
    if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else if cfg!(target_arch = "x86_64") {
        "x86_64"
    } else if cfg!(target_arch = "x86") {
        "x86"
    } else {
        "other"
    }
}

/// > For very low-level code, you may also find the `target_endian` and
/// > `target_pointer_width` options useful.
///
/// The `cfg` values agree with the compiler's actual target: the pointer width
/// matches `usize::BITS`, endianness is exactly one of little/big, and a
/// `target_arch`-gated helper selects code for this architecture.
#[allow(clippy::assertions_on_constants)] // `cfg!` folds to a constant; the assertion is the demo
pub fn architecture_options_describe_this_target() {
    let pointer_width = if cfg!(target_pointer_width = "64") {
        64
    } else if cfg!(target_pointer_width = "32") {
        32
    } else if cfg!(target_pointer_width = "16") {
        16
    } else {
        0
    };
    assert_eq!(pointer_width, usize::BITS);

    assert!(cfg!(target_endian = "little") || cfg!(target_endian = "big"));
    assert!(!(cfg!(target_endian = "little") && cfg!(target_endian = "big")));
    assert!(!target_arch_label().is_empty());
}

// ---------------------------------------------------------------------------
// Compiler options
// ---------------------------------------------------------------------------

/// Reports the ABI environment selected by `cfg(target_env = "...")`.
///
/// > For historical reasons, this value is often empty, especially on GNU
/// > platforms.
pub fn compile_time_target_env() -> &'static str {
    if cfg!(target_env = "gnu") {
        "gnu"
    } else if cfg!(target_env = "msvc") {
        "msvc"
    } else if cfg!(target_env = "musl") {
        "musl"
    } else {
        ""
    }
}

/// > These let you adapt your code to the platform ABI it is compiled against
/// > and are available through `target_env` with values like `gnu` , `msvc` ,
/// > and `musl` .
#[allow(clippy::assertions_on_constants)] // `cfg!` folds to a constant; the assertion is the demo
pub fn compiler_options_name_the_abi_environment() {
    let env = compile_time_target_env();
    assert!(matches!(env, "" | "gnu" | "msvc" | "musl"));
    assert_eq!(env == "gnu", cfg!(target_env = "gnu"));
    assert_eq!(env == "msvc", cfg!(target_env = "msvc"));
    assert_eq!(env == "musl", cfg!(target_env = "musl"));
}

// ---------------------------------------------------------------------------
// Combinations and `cfg_attr`
// ---------------------------------------------------------------------------

/// > Every `cfg` construct takes a single condition made up of options ... and
/// > the combinators `all` , `any` , and `not` , which do what you would probably
/// > expect.
///
/// `all(unix, windows)` is false on every ordinary target; `any` and `not`
/// compose the same way as boolean `||` and `!`.
#[allow(clippy::assertions_on_constants)] // `cfg!` folds to a constant; the assertion is the demo
pub fn combinators_compose_cfg_conditions() {
    assert!(!cfg!(all(unix, windows)));
    assert_eq!(
        cfg!(any(windows, target_os = "macos")),
        cfg!(windows) || cfg!(target_os = "macos")
    );
    assert_eq!(cfg!(not(unix)), !cfg!(unix));
}

/// A type that gains `PartialEq`/`Eq` only on Unix targets through
/// `#[cfg_attr(unix, derive(PartialEq, Eq))]`.
#[derive(Debug)]
#[cfg_attr(unix, derive(PartialEq, Eq))]
pub struct PlatformTag;

/// > Rust also has `#[cfg_attr(condition, attribute)]` , which is compiled as
/// > `#[attribute]` if `condition` holds and is a no-op otherwise.
///
/// On Unix the `derive(PartialEq, Eq)` attribute is present, so two tags
/// compare equal; elsewhere the `cfg_attr` is a no-op and the demo simply
/// constructs the tag.
pub fn cfg_attr_applies_an_attribute_when_the_condition_holds() {
    #[cfg(unix)]
    {
        let left = PlatformTag;
        let right = PlatformTag;
        assert_eq!(left, right);
    }
    #[cfg(not(unix))]
    {
        let _tag = PlatformTag;
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn os_options_match_the_target_family_runs() {
        os_options_match_the_target_family();
    }

    #[test]
    fn unit_tests_compile_the_crate_with_test_set_runs() {
        unit_tests_compile_the_crate_with_test_set();
    }

    #[test]
    #[cfg_attr(miri, ignore)]
    fn tool_options_let_miri_ignore_a_compute_heavy_test_runs() {
        tool_options_let_miri_ignore_a_compute_heavy_test();
    }

    #[test]
    fn architecture_options_describe_this_target_runs() {
        architecture_options_describe_this_target();
    }

    #[test]
    fn compiler_options_name_the_abi_environment_runs() {
        compiler_options_name_the_abi_environment();
    }

    #[test]
    fn combinators_compose_cfg_conditions_runs() {
        combinators_compose_cfg_conditions();
    }

    #[test]
    fn cfg_attr_applies_an_attribute_when_the_condition_holds_runs() {
        cfg_attr_applies_an_attribute_when_the_condition_holds();
    }
}
